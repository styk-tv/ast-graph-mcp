//! KV Cache Bridge
//!
//! Provides interface between AST graph and KV cache storage for inference acceleration.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use sha2::{Sha256, Digest};

use super::cache_manager::CacheManager;

/// Cache key for KV blocks
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CacheKey {
    /// Hash of AST node ID + version
    pub hash: String,
    /// Layer index in attention mechanism
    pub layer: usize,
    /// Block index within layer
    pub block_index: usize,
}

impl CacheKey {
    /// Create new cache key from components
    pub fn new(node_id: &str, layer: usize, block_index: usize) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(node_id.as_bytes());
        hasher.update(layer.to_le_bytes());
        hasher.update(block_index.to_le_bytes());
        let hash = format!("{:x}", hasher.finalize());

        Self {
            hash,
            layer,
            block_index,
        }
    }

    /// Create from symbol signature
    pub fn from_signature(signature: &str, layer: usize, block_index: usize) -> Self {
        Self::new(signature, layer, block_index)
    }

    /// Get stable string representation
    pub fn to_string(&self) -> String {
        format!("{}:{}:{}", self.hash, self.layer, self.block_index)
    }

    /// Parse from string
    pub fn from_string(s: &str) -> Result<Self> {
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() != 3 {
            return Err(anyhow!("Invalid cache key format: {}", s));
        }

        Ok(Self {
            hash: parts[0].to_string(),
            layer: parts[1].parse()?,
            block_index: parts[2].parse()?,
        })
    }
}

/// Cache block containing KV tensors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheBlock {
    /// Cache key
    pub key: CacheKey,
    /// Key tensor data (compressed)
    pub key_tensor: Vec<u8>,
    /// Value tensor data (compressed)
    pub value_tensor: Vec<u8>,
    /// Attention mask
    pub attention_mask: Option<Vec<u8>>,
    /// Block size in bytes
    pub size_bytes: usize,
    /// Last access timestamp
    pub last_access: i64,
}

impl CacheBlock {
    /// Create new cache block
    pub fn new(
        key: CacheKey,
        key_tensor: Vec<u8>,
        value_tensor: Vec<u8>,
        attention_mask: Option<Vec<u8>>,
    ) -> Self {
        let size_bytes = key_tensor.len() + value_tensor.len()
            + attention_mask.as_ref().map(|m| m.len()).unwrap_or(0);

        Self {
            key,
            key_tensor,
            value_tensor,
            attention_mask,
            size_bytes,
            last_access: chrono::Utc::now().timestamp(),
        }
    }

    /// Update last access time
    pub fn touch(&mut self) {
        self.last_access = chrono::Utc::now().timestamp();
    }

    /// Compress tensors using LZ4
    pub fn compress(&mut self) -> Result<()> {
        // TODO: Implement LZ4 compression for tensors
        // This would reduce memory footprint by ~3-5x
        Ok(())
    }

    /// Decompress tensors
    pub fn decompress(&mut self) -> Result<()> {
        // TODO: Implement LZ4 decompression
        Ok(())
    }
}

/// KV Cache Bridge
pub struct KvBridge {
    /// Cache storage
    cache: Arc<RwLock<HashMap<CacheKey, CacheBlock>>>,
    /// Cache manager for eviction
    manager: CacheManager,
}

impl KvBridge {
    /// Create new KV bridge
    pub fn new(manager: CacheManager) -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            manager,
        }
    }

    /// Store cache block
    pub async fn store_block(&mut self, block: CacheBlock) -> Result<()> {
        let key = block.key.clone();
        let size = block.size_bytes;

        // Check if we need to evict
        if !self.manager.can_allocate(size).await? {
            self.evict_blocks(size).await?;
        }

        // Store block
        let mut cache = self.cache.write().await;
        cache.insert(key.clone(), block);

        // Update manager
        self.manager.record_allocation(&key.to_string(), size).await?;

        Ok(())
    }

    /// Retrieve cache block
    pub async fn get_block(&self, key: &CacheKey) -> Result<Option<CacheBlock>> {
        let mut cache = self.cache.write().await;

        if let Some(block) = cache.get_mut(key) {
            // Update access time
            block.touch();
            self.manager.record_hit().await?;
            Ok(Some(block.clone()))
        } else {
            self.manager.record_miss().await?;
            Ok(None)
        }
    }

    /// Get multiple blocks in batch
    pub async fn get_blocks(&self, keys: &[CacheKey]) -> Result<Vec<Option<CacheBlock>>> {
        let mut results = Vec::new();
        for key in keys {
            results.push(self.get_block(key).await?);
        }
        Ok(results)
    }

    /// Check if block exists
    pub async fn has_block(&self, key: &CacheKey) -> bool {
        let cache = self.cache.read().await;
        cache.contains_key(key)
    }

    /// Evict blocks to free memory
    async fn evict_blocks(&mut self, needed_bytes: usize) -> Result<()> {
        let keys_to_evict = self.manager.get_eviction_candidates(needed_bytes).await?;

        let mut cache = self.cache.write().await;
        for key_str in keys_to_evict {
            if let Ok(key) = CacheKey::from_string(&key_str) {
                if let Some(block) = cache.remove(&key) {
                    self.manager.record_eviction(&key_str, block.size_bytes).await?;
                }
            }
        }

        Ok(())
    }

    /// Clear all cache blocks
    pub async fn clear(&mut self) -> Result<()> {
        let mut cache = self.cache.write().await;
        cache.clear();
        self.manager.clear().await?;
        Ok(())
    }

    /// Get cache size in bytes
    pub async fn size_bytes(&self) -> usize {
        let cache = self.cache.read().await;
        cache.values().map(|b| b.size_bytes).sum()
    }

    /// Get number of cached blocks
    pub async fn block_count(&self) -> usize {
        let cache = self.cache.read().await;
        cache.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::cache_manager::EvictionPolicy;

    #[test]
    fn test_cache_key_creation() {
        let key = CacheKey::new("test_node", 0, 0);
        assert!(!key.hash.is_empty());
        assert_eq!(key.layer, 0);
        assert_eq!(key.block_index, 0);
    }

    #[test]
    fn test_cache_key_serialization() {
        let key = CacheKey::new("test_node", 1, 2);
        let serialized = key.to_string();
        let deserialized = CacheKey::from_string(&serialized).unwrap();
        assert_eq!(key.hash, deserialized.hash);
        assert_eq!(key.layer, deserialized.layer);
        assert_eq!(key.block_index, deserialized.block_index);
    }

    #[tokio::test]
    async fn test_kv_bridge_store_retrieve() {
        let manager = CacheManager::new(1024 * 1024, EvictionPolicy::Lru).unwrap();
        let bridge = KvBridge::new(manager);

        let key = CacheKey::new("test", 0, 0);
        let block = CacheBlock::new(
            key.clone(),
            vec![1, 2, 3, 4],
            vec![5, 6, 7, 8],
            None,
        );

        // Store and retrieve
        let mut bridge_mut = bridge;
        bridge_mut.store_block(block.clone()).await.unwrap();
        let retrieved = bridge_mut.get_block(&key).await.unwrap();

        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().key_tensor, vec![1, 2, 3, 4]);
    }
}
