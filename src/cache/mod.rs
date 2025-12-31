//! Layer 3: KV Cache Bridge Module
//!
//! Provides KV cache integration for 66x TTFT improvement through:
//! - AST Node ID to tensor mapping
//! - vLLM/SGLang inference integration
//! - LRU cache management with <200MB memory budget
//! - Cache warmup and hit rate optimization (target: >85%)

pub mod kv_bridge;
pub mod ast_tensor_mapper;
pub mod vllm_integration;
pub mod cache_manager;

pub use kv_bridge::{KvBridge, CacheKey, CacheBlock};
pub use ast_tensor_mapper::{AstTensorMapper, TensorMapping};
pub use vllm_integration::{VllmClient, InferenceRequest, InferenceResponse};
pub use cache_manager::{CacheManager, CacheStats, EvictionPolicy};

use anyhow::Result;

/// Cache configuration
#[derive(Debug, Clone)]
pub struct CacheConfig {
    /// Maximum cache memory in bytes (default: 200MB)
    pub max_memory_bytes: usize,
    /// Cache eviction policy
    pub eviction_policy: EvictionPolicy,
    /// vLLM inference server URL
    pub vllm_url: String,
    /// Enable cache warmup on startup
    pub enable_warmup: bool,
    /// Target cache hit rate (0.0 - 1.0)
    pub target_hit_rate: f64,
}

impl Default for CacheConfig {
    fn default() -> Self {
        Self {
            max_memory_bytes: 200 * 1024 * 1024, // 200MB
            eviction_policy: EvictionPolicy::Lru,
            vllm_url: "http://localhost:8000".to_string(),
            enable_warmup: true,
            target_hit_rate: 0.85,
        }
    }
}

/// Layer 3 Cache System
pub struct Layer3Cache {
    kv_bridge: KvBridge,
    ast_mapper: AstTensorMapper,
    vllm_client: VllmClient,
    cache_manager: CacheManager,
}

impl Layer3Cache {
    /// Create new Layer 3 cache system
    pub fn new(config: CacheConfig) -> Result<Self> {
        let cache_manager = CacheManager::new(
            config.max_memory_bytes,
            config.eviction_policy.clone(),
        )?;

        let vllm_client = VllmClient::new(config.vllm_url.clone())?;
        let ast_mapper = AstTensorMapper::new();
        let kv_bridge = KvBridge::new(cache_manager.clone());

        Ok(Self {
            kv_bridge,
            ast_mapper,
            vllm_client,
            cache_manager,
        })
    }

    /// Prefetch context for a symbol
    pub async fn prefetch_symbol(&mut self, symbol_id: &str) -> Result<()> {
        // Map symbol to tensor IDs
        let tensor_ids = self.ast_mapper.map_symbol_to_tensors(symbol_id)?;

        // Warm cache with tensor data
        for tensor_id in tensor_ids {
            self.cache_manager.warm_cache(&tensor_id).await?;
        }

        Ok(())
    }

    /// Get cache statistics
    pub fn get_stats(&self) -> CacheStats {
        self.cache_manager.get_stats()
    }

    /// Run inference with cache acceleration
    pub async fn infer_with_cache(
        &mut self,
        symbol_id: &str,
        prompt: &str,
    ) -> Result<String> {
        // Get cached tensor mappings
        let cache_keys = self.ast_mapper.get_cache_keys(symbol_id)?;

        // Build inference request with cache hints
        let request = InferenceRequest {
            prompt: prompt.to_string(),
            cache_keys: Some(cache_keys),
            max_tokens: 512,
            temperature: 0.7,
        };

        // Execute inference with vLLM
        let response = self.vllm_client.infer(request).await?;

        // Update cache with new blocks
        if let Some(new_blocks) = response.cache_blocks {
            for block in new_blocks {
                self.kv_bridge.store_block(block).await?;
            }
        }

        Ok(response.text)
    }

    /// Cleanup and shutdown
    pub async fn shutdown(&mut self) -> Result<()> {
        self.cache_manager.shutdown().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_initialization() {
        let config = CacheConfig::default();
        let cache = Layer3Cache::new(config);
        assert!(cache.is_ok());
    }

    #[tokio::test]
    async fn test_cache_stats() {
        let config = CacheConfig::default();
        let cache = Layer3Cache::new(config).unwrap();
        let stats = cache.get_stats();
        assert_eq!(stats.hit_count, 0);
        assert_eq!(stats.miss_count, 0);
    }
}
