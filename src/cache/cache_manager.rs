//! Cache Manager
//!
//! Manages cache eviction, memory budget, and performance tracking.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Cache eviction policy
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvictionPolicy {
    /// Least Recently Used
    Lru,
    /// Least Frequently Used
    Lfu,
    /// Time-To-Live based
    Ttl,
}

/// Cache statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    /// Total cache hits
    pub hit_count: u64,
    /// Total cache misses
    pub miss_count: u64,
    /// Hit rate (0.0 - 1.0)
    pub hit_rate: f64,
    /// Total evictions
    pub eviction_count: u64,
    /// Current memory usage (bytes)
    pub memory_used_bytes: usize,
    /// Maximum memory budget (bytes)
    pub memory_limit_bytes: usize,
    /// Memory utilization (0.0 - 1.0)
    pub memory_utilization: f64,
    /// Number of cached items
    pub item_count: usize,
}

impl CacheStats {
    fn new(memory_limit: usize) -> Self {
        Self {
            hit_count: 0,
            miss_count: 0,
            hit_rate: 0.0,
            eviction_count: 0,
            memory_used_bytes: 0,
            memory_limit_bytes: memory_limit,
            memory_utilization: 0.0,
            item_count: 0,
        }
    }

    fn update(&mut self) {
        let total = self.hit_count + self.miss_count;
        self.hit_rate = if total > 0 {
            self.hit_count as f64 / total as f64
        } else {
            0.0
        };

        self.memory_utilization = if self.memory_limit_bytes > 0 {
            self.memory_used_bytes as f64 / self.memory_limit_bytes as f64
        } else {
            0.0
        };
    }
}

/// LRU cache entry
#[derive(Debug, Clone)]
struct LruEntry {
    key: String,
    size_bytes: usize,
    last_access: i64,
    access_count: u64,
}

/// Cache Manager
#[derive(Clone)]
pub struct CacheManager {
    /// Eviction policy
    policy: EvictionPolicy,
    /// Cache statistics
    stats: Arc<RwLock<CacheStats>>,
    /// LRU queue
    lru_queue: Arc<RwLock<VecDeque<String>>>,
    /// Entry metadata
    entries: Arc<RwLock<HashMap<String, LruEntry>>>,
}

impl CacheManager {
    /// Create new cache manager
    pub fn new(memory_limit: usize, policy: EvictionPolicy) -> Result<Self> {
        Ok(Self {
            policy,
            stats: Arc::new(RwLock::new(CacheStats::new(memory_limit))),
            lru_queue: Arc::new(RwLock::new(VecDeque::new())),
            entries: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    /// Check if allocation is possible
    pub async fn can_allocate(&self, size: usize) -> Result<bool> {
        let stats = self.stats.read().await;
        Ok(stats.memory_used_bytes + size <= stats.memory_limit_bytes)
    }

    /// Record allocation
    pub async fn record_allocation(&self, key: &str, size: usize) -> Result<()> {
        let mut stats = self.stats.write().await;
        let mut entries = self.entries.write().await;
        let mut lru_queue = self.lru_queue.write().await;

        let entry = LruEntry {
            key: key.to_string(),
            size_bytes: size,
            last_access: chrono::Utc::now().timestamp(),
            access_count: 1,
        };

        entries.insert(key.to_string(), entry);
        lru_queue.push_back(key.to_string());

        stats.memory_used_bytes += size;
        stats.item_count += 1;
        stats.update();

        Ok(())
    }

    /// Record cache hit
    pub async fn record_hit(&self) -> Result<()> {
        let mut stats = self.stats.write().await;
        stats.hit_count += 1;
        stats.update();
        Ok(())
    }

    /// Record cache miss
    pub async fn record_miss(&self) -> Result<()> {
        let mut stats = self.stats.write().await;
        stats.miss_count += 1;
        stats.update();
        Ok(())
    }

    /// Record eviction
    pub async fn record_eviction(&self, key: &str, size: usize) -> Result<()> {
        let mut stats = self.stats.write().await;
        let mut entries = self.entries.write().await;

        entries.remove(key);
        stats.memory_used_bytes = stats.memory_used_bytes.saturating_sub(size);
        stats.eviction_count += 1;
        stats.item_count = stats.item_count.saturating_sub(1);
        stats.update();

        Ok(())
    }

    /// Get eviction candidates
    pub async fn get_eviction_candidates(&self, needed_bytes: usize) -> Result<Vec<String>> {
        let mut candidates = Vec::new();
        let mut freed_bytes = 0;

        match self.policy {
            EvictionPolicy::Lru => {
                let mut lru_queue = self.lru_queue.write().await;
                let entries = self.entries.read().await;

                while freed_bytes < needed_bytes && !lru_queue.is_empty() {
                    if let Some(key) = lru_queue.pop_front() {
                        if let Some(entry) = entries.get(&key) {
                            freed_bytes += entry.size_bytes;
                            candidates.push(key);
                        }
                    }
                }
            }
            EvictionPolicy::Lfu => {
                // Sort by access count
                let entries = self.entries.read().await;
                let mut sorted: Vec<_> = entries.values().collect();
                sorted.sort_by_key(|e| e.access_count);

                for entry in sorted {
                    if freed_bytes >= needed_bytes {
                        break;
                    }
                    freed_bytes += entry.size_bytes;
                    candidates.push(entry.key.clone());
                }
            }
            EvictionPolicy::Ttl => {
                // Evict oldest entries
                let entries = self.entries.read().await;
                let mut sorted: Vec<_> = entries.values().collect();
                sorted.sort_by_key(|e| e.last_access);

                for entry in sorted {
                    if freed_bytes >= needed_bytes {
                        break;
                    }
                    freed_bytes += entry.size_bytes;
                    candidates.push(entry.key.clone());
                }
            }
        }

        Ok(candidates)
    }

    /// Warm cache (prefetch)
    pub async fn warm_cache(&self, _key: &str) -> Result<()> {
        // TODO: Implement cache warmup strategy
        // This would prefetch frequently used blocks
        Ok(())
    }

    /// Get statistics
    pub fn get_stats(&self) -> CacheStats {
        // Use blocking read since this is called from sync context
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                self.stats.read().await.clone()
            })
        })
    }

    /// Clear cache
    pub async fn clear(&self) -> Result<()> {
        let mut stats = self.stats.write().await;
        let mut entries = self.entries.write().await;
        let mut lru_queue = self.lru_queue.write().await;

        entries.clear();
        lru_queue.clear();
        stats.memory_used_bytes = 0;
        stats.item_count = 0;
        stats.update();

        Ok(())
    }

    /// Shutdown cache manager
    pub async fn shutdown(&self) -> Result<()> {
        self.clear().await?;
        Ok(())
    }

    /// Update entry access time
    pub async fn touch_entry(&self, key: &str) -> Result<()> {
        let mut entries = self.entries.write().await;

        if let Some(entry) = entries.get_mut(key) {
            entry.last_access = chrono::Utc::now().timestamp();
            entry.access_count += 1;

            // Move to end of LRU queue
            let mut lru_queue = self.lru_queue.write().await;
            if let Some(pos) = lru_queue.iter().position(|k| k == key) {
                lru_queue.remove(pos);
                lru_queue.push_back(key.to_string());
            }
        }

        Ok(())
    }

    /// Get memory usage breakdown
    pub async fn memory_breakdown(&self) -> HashMap<String, usize> {
        let entries = self.entries.read().await;
        let mut breakdown = HashMap::new();

        for (key, entry) in entries.iter() {
            breakdown.insert(key.clone(), entry.size_bytes);
        }

        breakdown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_manager_creation() {
        let manager = CacheManager::new(1024 * 1024, EvictionPolicy::Lru);
        assert!(manager.is_ok());
    }

    #[tokio::test]
    async fn test_allocation_tracking() {
        let manager = CacheManager::new(1024, EvictionPolicy::Lru).unwrap();

        assert!(manager.can_allocate(512).await.unwrap());
        manager.record_allocation("test1", 512).await.unwrap();

        let stats = manager.stats.read().await;
        assert_eq!(stats.memory_used_bytes, 512);
        assert_eq!(stats.item_count, 1);
    }

    #[tokio::test]
    async fn test_hit_rate_calculation() {
        let manager = CacheManager::new(1024, EvictionPolicy::Lru).unwrap();

        manager.record_hit().await.unwrap();
        manager.record_hit().await.unwrap();
        manager.record_miss().await.unwrap();

        let stats = manager.stats.read().await;
        assert_eq!(stats.hit_rate, 2.0 / 3.0);
    }

    #[tokio::test]
    async fn test_lru_eviction() {
        let manager = CacheManager::new(1024, EvictionPolicy::Lru).unwrap();

        manager.record_allocation("key1", 512).await.unwrap();
        manager.record_allocation("key2", 512).await.unwrap();

        let candidates = manager.get_eviction_candidates(600).await.unwrap();
        assert!(!candidates.is_empty());
        assert_eq!(candidates[0], "key1"); // Oldest entry
    }
}
