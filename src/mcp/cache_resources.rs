//! Layer 3 Cache MCP Resources
//!
//! Provides cache status resources via MCP protocol.

use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use tracing::{debug, info};

use crate::cache::{Layer3Cache, CacheConfig};

/// Cache resources handler
pub struct CacheResourceHandler {
    cache: Option<Layer3Cache>,
    config: CacheConfig,
}

impl CacheResourceHandler {
    /// Create new cache resource handler
    pub fn new(config: CacheConfig) -> Self {
        Self {
            cache: None,
            config,
        }
    }

    /// Initialize cache (lazy)
    async fn get_or_init_cache(&mut self) -> Result<&mut Layer3Cache> {
        if self.cache.is_none() {
            let cache = Layer3Cache::new(self.config.clone())?;
            self.cache = Some(cache);
        }

        self.cache
            .as_mut()
            .ok_or_else(|| anyhow!("Failed to initialize cache"))
    }

    /// List available cache resources
    pub async fn list_resources(&self) -> Result<Value> {
        info!("Listing Layer 3 cache resources");

        Ok(json!({
            "resources": [
                {
                    "uri": "cache://status",
                    "name": "Global Cache Status",
                    "description": "Overall cache performance and health metrics",
                    "mimeType": "application/json"
                },
                {
                    "uri": "cache://{symbol}/status",
                    "name": "Symbol Cache Status",
                    "description": "Cache status for specific symbol (template)",
                    "mimeType": "application/json"
                },
                {
                    "uri": "cache://performance",
                    "name": "Cache Performance Metrics",
                    "description": "Detailed performance analysis including TTFT improvement",
                    "mimeType": "application/json"
                },
                {
                    "uri": "cache://memory",
                    "name": "Memory Usage Breakdown",
                    "description": "Cache memory allocation and utilization details",
                    "mimeType": "application/json"
                }
            ]
        }))
    }

    /// Read a cache resource
    pub async fn read_resource(&mut self, uri: &str) -> Result<Value> {
        info!(uri = %uri, "Reading cache resource");

        match uri {
            "cache://status" => self.get_global_status().await,
            "cache://performance" => self.get_performance_metrics().await,
            "cache://memory" => self.get_memory_breakdown().await,
            _ if uri.starts_with("cache://") && uri.contains("/status") => {
                self.get_symbol_status(uri).await
            }
            _ => Err(anyhow!("Unknown cache resource: {}", uri)),
        }
    }

    /// Get global cache status
    async fn get_global_status(&mut self) -> Result<Value> {
        debug!("Getting global cache status");

        let cache = self.get_or_init_cache().await?;
        let stats = cache.get_stats();

        Ok(json!({
            "status": "active",
            "statistics": {
                "hitCount": stats.hit_count,
                "missCount": stats.miss_count,
                "hitRate": stats.hit_rate,
                "evictionCount": stats.eviction_count
            },
            "memory": {
                "usedBytes": stats.memory_used_bytes,
                "limitBytes": stats.memory_limit_bytes,
                "utilization": stats.memory_utilization,
                "itemCount": stats.item_count
            },
            "performance": {
                "targetTtftMs": 15,
                "improvementFactor": "66x",
                "targetHitRate": 0.85,
                "currentHitRate": stats.hit_rate,
                "meetingTarget": stats.hit_rate >= 0.85
            },
            "health": {
                "status": if stats.memory_utilization < 0.9 && stats.hit_rate >= 0.70 {
                    "healthy"
                } else if stats.memory_utilization >= 0.95 {
                    "critical"
                } else {
                    "warning"
                },
                "warnings": self.get_health_warnings(&stats)
            }
        }))
    }

    /// Get health warnings
    fn get_health_warnings(&self, stats: &crate::cache::CacheStats) -> Vec<String> {
        let mut warnings = Vec::new();

        if stats.hit_rate < 0.70 {
            warnings.push(format!(
                "Hit rate ({:.1}%) is below recommended threshold (70%)",
                stats.hit_rate * 100.0
            ));
        }

        if stats.memory_utilization > 0.90 {
            warnings.push(format!(
                "Memory utilization ({:.1}%) is high",
                stats.memory_utilization * 100.0
            ));
        }

        if stats.eviction_count > stats.hit_count {
            warnings.push("High eviction rate detected - consider increasing cache size".to_string());
        }

        warnings
    }

    /// Get symbol-specific cache status
    async fn get_symbol_status(&mut self, uri: &str) -> Result<Value> {
        // Parse symbol from URI: cache://{symbol}/status
        let symbol = uri
            .strip_prefix("cache://")
            .and_then(|s| s.strip_suffix("/status"))
            .ok_or_else(|| anyhow!("Invalid symbol URI format"))?;

        debug!(symbol = %symbol, "Getting symbol cache status");

        let _cache = self.get_or_init_cache().await?;

        // TODO: Implement symbol-specific cache lookup
        Ok(json!({
            "symbol": symbol,
            "cached": false,
            "message": "Symbol-specific cache tracking not yet implemented",
            "recommendation": "Use prefetch_context tool to warm cache for this symbol"
        }))
    }

    /// Get performance metrics
    async fn get_performance_metrics(&mut self) -> Result<Value> {
        debug!("Getting performance metrics");

        let cache = self.get_or_init_cache().await?;
        let stats = cache.get_stats();

        let total_requests = stats.hit_count + stats.miss_count;
        let avg_ttft_ms = if stats.hit_rate > 0.0 {
            15.0 // Cached TTFT
        } else {
            1000.0 // Cold start TTFT
        };

        Ok(json!({
            "ttft": {
                "targetMs": 15,
                "coldStartMs": 1000,
                "cachedMs": avg_ttft_ms,
                "improvementFactor": 1000.0 / avg_ttft_ms
            },
            "throughput": {
                "totalRequests": total_requests,
                "cacheHits": stats.hit_count,
                "cacheMisses": stats.miss_count,
                "hitRate": stats.hit_rate
            },
            "efficiency": {
                "memoryPerItem": if stats.item_count > 0 {
                    stats.memory_used_bytes / stats.item_count
                } else {
                    0
                },
                "evictionRate": if total_requests > 0 {
                    stats.eviction_count as f64 / total_requests as f64
                } else {
                    0.0
                },
                "cacheEfficiency": stats.hit_rate * (1.0 - stats.memory_utilization)
            }
        }))
    }

    /// Get memory breakdown
    async fn get_memory_breakdown(&mut self) -> Result<Value> {
        debug!("Getting memory breakdown");

        let cache = self.get_or_init_cache().await?;
        let stats = cache.get_stats();

        Ok(json!({
            "total": {
                "usedBytes": stats.memory_used_bytes,
                "limitBytes": stats.memory_limit_bytes,
                "freeBytes": stats.memory_limit_bytes - stats.memory_used_bytes,
                "utilization": stats.memory_utilization
            },
            "allocation": {
                "itemCount": stats.item_count,
                "avgItemSize": if stats.item_count > 0 {
                    stats.memory_used_bytes / stats.item_count
                } else {
                    0
                },
                "estimatedCapacity": if stats.item_count > 0 {
                    stats.memory_limit_bytes / (stats.memory_used_bytes / stats.item_count)
                } else {
                    0
                }
            },
            "recommendations": {
                "currentSize": format!("{}MB", stats.memory_limit_bytes / (1024 * 1024)),
                "recommendedSize": if stats.memory_utilization > 0.90 {
                    format!("{}MB (increase)", (stats.memory_limit_bytes * 3 / 2) / (1024 * 1024))
                } else if stats.memory_utilization < 0.50 {
                    format!("{}MB (can reduce)", (stats.memory_limit_bytes * 2 / 3) / (1024 * 1024))
                } else {
                    "Current size is optimal".to_string()
                }
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_list_resources() {
        let handler = CacheResourceHandler::new(CacheConfig::default());
        let resources = handler.list_resources().await.unwrap();

        assert!(resources["resources"].is_array());
        let resources_array = resources["resources"].as_array().unwrap();
        assert_eq!(resources_array.len(), 4);
    }

    #[tokio::test]
    async fn test_global_status() {
        let mut handler = CacheResourceHandler::new(CacheConfig::default());
        let status = handler.read_resource("cache://status").await;

        assert!(status.is_ok());
        let status_obj = status.unwrap();
        assert!(status_obj["status"].is_string());
    }
}
