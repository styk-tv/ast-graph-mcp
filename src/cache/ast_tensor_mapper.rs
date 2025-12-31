//! AST Node ID to Tensor Mapping
//!
//! Maps AST symbol IDs to stable tensor cache keys for efficient retrieval.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use sha2::{Sha256, Digest};

use super::kv_bridge::CacheKey;

/// Tensor mapping for an AST node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TensorMapping {
    /// Symbol ID
    pub symbol_id: String,
    /// Symbol signature (for stable hashing)
    pub signature: String,
    /// Number of attention layers
    pub num_layers: usize,
    /// Blocks per layer
    pub blocks_per_layer: usize,
    /// Total cache keys
    pub cache_keys: Vec<CacheKey>,
}

impl TensorMapping {
    /// Create new tensor mapping
    pub fn new(symbol_id: String, signature: String, num_layers: usize) -> Self {
        let blocks_per_layer = 4; // Default: 4 blocks per layer
        let mut cache_keys = Vec::new();

        // Generate cache keys for all layers and blocks
        for layer in 0..num_layers {
            for block_idx in 0..blocks_per_layer {
                let key = CacheKey::from_signature(&signature, layer, block_idx);
                cache_keys.push(key);
            }
        }

        Self {
            symbol_id,
            signature,
            num_layers,
            blocks_per_layer,
            cache_keys,
        }
    }

    /// Get cache key for specific layer and block
    pub fn get_key(&self, layer: usize, block_index: usize) -> Option<&CacheKey> {
        if layer >= self.num_layers || block_index >= self.blocks_per_layer {
            return None;
        }
        let idx = layer * self.blocks_per_layer + block_index;
        self.cache_keys.get(idx)
    }

    /// Get all cache keys
    pub fn all_keys(&self) -> &[CacheKey] {
        &self.cache_keys
    }

    /// Get memory footprint estimate
    pub fn estimated_memory_bytes(&self) -> usize {
        // Assume each block is ~128KB (typical for transformer layers)
        const BLOCK_SIZE: usize = 128 * 1024;
        self.cache_keys.len() * BLOCK_SIZE
    }
}

/// AST to Tensor Mapper
pub struct AstTensorMapper {
    /// Mappings cache
    mappings: HashMap<String, TensorMapping>,
    /// Default number of attention layers
    default_layers: usize,
}

impl AstTensorMapper {
    /// Create new mapper
    pub fn new() -> Self {
        Self {
            mappings: HashMap::new(),
            default_layers: 32, // Default for most LLMs
        }
    }

    /// Map symbol to tensor IDs
    pub fn map_symbol_to_tensors(&mut self, symbol_id: &str) -> Result<Vec<String>> {
        let mapping = self.get_or_create_mapping(symbol_id)?;
        Ok(mapping
            .cache_keys
            .iter()
            .map(|k| k.to_string())
            .collect())
    }

    /// Get cache keys for symbol
    pub fn get_cache_keys(&mut self, symbol_id: &str) -> Result<Vec<CacheKey>> {
        let mapping = self.get_or_create_mapping(symbol_id)?;
        Ok(mapping.cache_keys.clone())
    }

    /// Get or create mapping for symbol
    fn get_or_create_mapping(&mut self, symbol_id: &str) -> Result<&TensorMapping> {
        if !self.mappings.contains_key(symbol_id) {
            // Generate signature from symbol ID
            let signature = self.generate_signature(symbol_id);
            let mapping = TensorMapping::new(
                symbol_id.to_string(),
                signature,
                self.default_layers,
            );
            self.mappings.insert(symbol_id.to_string(), mapping);
        }

        self.mappings
            .get(symbol_id)
            .ok_or_else(|| anyhow!("Failed to create mapping for symbol: {}", symbol_id))
    }

    /// Generate stable signature for symbol
    fn generate_signature(&self, symbol_id: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(symbol_id.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Update mapping with new signature
    pub fn update_signature(&mut self, symbol_id: &str, new_signature: &str) -> Result<()> {
        if let Some(mapping) = self.mappings.get_mut(symbol_id) {
            // Regenerate cache keys with new signature
            let mut new_keys = Vec::new();
            for layer in 0..mapping.num_layers {
                for block_idx in 0..mapping.blocks_per_layer {
                    let key = CacheKey::from_signature(new_signature, layer, block_idx);
                    new_keys.push(key);
                }
            }
            mapping.signature = new_signature.to_string();
            mapping.cache_keys = new_keys;
            Ok(())
        } else {
            Err(anyhow!("Symbol not found: {}", symbol_id))
        }
    }

    /// Get mapping statistics
    pub fn stats(&self) -> MapperStats {
        let total_symbols = self.mappings.len();
        let total_keys = self
            .mappings
            .values()
            .map(|m| m.cache_keys.len())
            .sum();
        let estimated_memory: usize = self
            .mappings
            .values()
            .map(|m| m.estimated_memory_bytes())
            .sum();

        MapperStats {
            total_symbols,
            total_cache_keys: total_keys,
            estimated_memory_bytes: estimated_memory,
            avg_keys_per_symbol: if total_symbols > 0 {
                total_keys as f64 / total_symbols as f64
            } else {
                0.0
            },
        }
    }

    /// Clear all mappings
    pub fn clear(&mut self) {
        self.mappings.clear();
    }

    /// Set default number of layers
    pub fn set_default_layers(&mut self, layers: usize) {
        self.default_layers = layers;
    }

    /// Batch map multiple symbols
    pub fn batch_map(&mut self, symbol_ids: &[&str]) -> Result<HashMap<String, Vec<CacheKey>>> {
        let mut results = HashMap::new();
        for symbol_id in symbol_ids {
            let keys = self.get_cache_keys(symbol_id)?;
            results.insert(symbol_id.to_string(), keys);
        }
        Ok(results)
    }
}

impl Default for AstTensorMapper {
    fn default() -> Self {
        Self::new()
    }
}

/// Mapper statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapperStats {
    pub total_symbols: usize,
    pub total_cache_keys: usize,
    pub estimated_memory_bytes: usize,
    pub avg_keys_per_symbol: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tensor_mapping_creation() {
        let mapping = TensorMapping::new(
            "test_symbol".to_string(),
            "sig123".to_string(),
            32,
        );

        assert_eq!(mapping.num_layers, 32);
        assert_eq!(mapping.blocks_per_layer, 4);
        assert_eq!(mapping.cache_keys.len(), 32 * 4);
    }

    #[test]
    fn test_tensor_mapping_get_key() {
        let mapping = TensorMapping::new(
            "test".to_string(),
            "sig".to_string(),
            2,
        );

        let key = mapping.get_key(0, 0);
        assert!(key.is_some());

        let invalid = mapping.get_key(10, 10);
        assert!(invalid.is_none());
    }

    #[test]
    fn test_ast_tensor_mapper() {
        let mut mapper = AstTensorMapper::new();

        let keys = mapper.get_cache_keys("test_symbol").unwrap();
        assert!(!keys.is_empty());

        let stats = mapper.stats();
        assert_eq!(stats.total_symbols, 1);
    }

    #[test]
    fn test_signature_generation() {
        let mapper = AstTensorMapper::new();
        let sig1 = mapper.generate_signature("symbol1");
        let sig2 = mapper.generate_signature("symbol2");

        assert_ne!(sig1, sig2);

        // Same input should give same signature
        let sig1_again = mapper.generate_signature("symbol1");
        assert_eq!(sig1, sig1_again);
    }

    #[test]
    fn test_batch_map() {
        let mut mapper = AstTensorMapper::new();
        let symbols = vec!["sym1", "sym2", "sym3"];

        let results = mapper.batch_map(&symbols).unwrap();
        assert_eq!(results.len(), 3);
        assert!(results.contains_key("sym1"));
    }
}
