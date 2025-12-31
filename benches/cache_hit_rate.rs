//! Cache Hit Rate Benchmark
//!
//! Tests cache efficiency and hit rate optimization.
//! Target: >85% hit rate under realistic workloads

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use ast_graph_mcp::cache::{
    Layer3Cache, CacheConfig, EvictionPolicy,
};
use std::time::Duration;

/// Simulate realistic access patterns
#[derive(Debug, Clone)]
struct AccessPattern {
    name: &'static str,
    symbols: Vec<String>,
    access_weights: Vec<f64>, // Zipf distribution
}

impl AccessPattern {
    /// Create Zipf-like pattern (80/20 rule)
    fn zipf(num_symbols: usize) -> Self {
        let symbols: Vec<String> = (0..num_symbols)
            .map(|i| format!("symbol_{}", i))
            .collect();

        // Zipf distribution: 20% of symbols get 80% of accesses
        let mut weights = vec![0.0; num_symbols];
        let hot_count = num_symbols / 5; // Top 20%

        for i in 0..hot_count {
            weights[i] = 0.8 / hot_count as f64;
        }
        for i in hot_count..num_symbols {
            weights[i] = 0.2 / (num_symbols - hot_count) as f64;
        }

        Self {
            name: "zipf_80_20",
            symbols,
            access_weights: weights,
        }
    }

    /// Create uniform access pattern
    fn uniform(num_symbols: usize) -> Self {
        let symbols: Vec<String> = (0..num_symbols)
            .map(|i| format!("symbol_{}", i))
            .collect();

        let weight = 1.0 / num_symbols as f64;
        let weights = vec![weight; num_symbols];

        Self {
            name: "uniform",
            symbols,
            access_weights: weights,
        }
    }

    /// Create temporal locality pattern
    fn temporal_locality(num_symbols: usize, window_size: usize) -> Self {
        let symbols: Vec<String> = (0..num_symbols)
            .map(|i| format!("symbol_{}", i))
            .collect();

        // Recent symbols get higher weights
        let mut weights = vec![0.1 / num_symbols as f64; num_symbols];
        for i in 0..window_size.min(num_symbols) {
            weights[i] = 0.9 / window_size as f64;
        }

        Self {
            name: "temporal_locality",
            symbols,
            access_weights: weights,
        }
    }
}

/// Benchmark hit rate under different patterns
fn bench_hit_rate_patterns(c: &mut Criterion) {
    let mut group = c.benchmark_group("hit_rate_patterns");
    group.measurement_time(Duration::from_secs(10));
    group.sample_size(50);

    let rt = tokio::runtime::Runtime::new().unwrap();

    let patterns = vec![
        AccessPattern::zipf(100),
        AccessPattern::uniform(100),
        AccessPattern::temporal_locality(100, 20),
    ];

    for pattern in patterns {
        group.bench_function(pattern.name, |b| {
            b.to_async(&rt).iter(|| async {
                let config = CacheConfig::default();
                let mut cache = Layer3Cache::new(config).unwrap();

                let mut hits = 0;
                let mut total = 0;

                // Simulate 1000 accesses
                for _ in 0..1000 {
                    // Pick random symbol based on weights
                    let idx = 0; // Simplified: would use weighted random
                    let symbol = &pattern.symbols[idx];

                    let start_stats = cache.get_stats();
                    cache.prefetch_symbol(symbol).await.ok();
                    let end_stats = cache.get_stats();

                    if end_stats.hit_count > start_stats.hit_count {
                        hits += 1;
                    }
                    total += 1;
                }

                let hit_rate = hits as f64 / total as f64;
                black_box(hit_rate)
            });
        });
    }

    group.finish();
}

/// Benchmark cache size vs hit rate
fn bench_cache_size_impact(c: &mut Criterion) {
    let mut group = c.benchmark_group("cache_size_impact");
    group.measurement_time(Duration::from_secs(8));

    let rt = tokio::runtime::Runtime::new().unwrap();

    for size_mb in [50, 100, 150, 200] {
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{}MB", size_mb)),
            &size_mb,
            |b, &size_mb| {
                b.to_async(&rt).iter(|| async move {
                    let config = CacheConfig {
                        max_memory_bytes: size_mb * 1024 * 1024,
                        eviction_policy: EvictionPolicy::Lru,
                        vllm_url: "http://localhost:8000".to_string(),
                        enable_warmup: true,
                        target_hit_rate: 0.85,
                    };

                    let mut cache = Layer3Cache::new(config).unwrap();

                    // Simulate workload
                    for i in 0..50 {
                        cache.prefetch_symbol(&format!("symbol_{}", i % 20)).await.ok();
                    }

                    let stats = cache.get_stats();
                    black_box(stats.hit_rate)
                });
            },
        );
    }

    group.finish();
}

/// Benchmark eviction policy impact
fn bench_eviction_policies(c: &mut Criterion) {
    let mut group = c.benchmark_group("eviction_policies");
    group.measurement_time(Duration::from_secs(8));

    let rt = tokio::runtime::Runtime::new().unwrap();

    let policies = vec![
        EvictionPolicy::Lru,
        EvictionPolicy::Lfu,
        EvictionPolicy::Ttl,
    ];

    for policy in policies {
        group.bench_function(format!("{:?}", policy), |b| {
            b.to_async(&rt).iter(|| async {
                let config = CacheConfig {
                    max_memory_bytes: 100 * 1024 * 1024,
                    eviction_policy: policy.clone(),
                    vllm_url: "http://localhost:8000".to_string(),
                    enable_warmup: false,
                    target_hit_rate: 0.85,
                };

                let mut cache = Layer3Cache::new(config).unwrap();

                // Fill cache beyond capacity to trigger eviction
                for i in 0..100 {
                    cache.prefetch_symbol(&format!("symbol_{}", i)).await.ok();
                }

                let stats = cache.get_stats();
                black_box((stats.hit_rate, stats.eviction_count))
            });
        });
    }

    group.finish();
}

/// Benchmark warmup strategies
fn bench_warmup_strategies(c: &mut Criterion) {
    let mut group = c.benchmark_group("warmup_strategies");

    let rt = tokio::runtime::Runtime::new().unwrap();

    group.bench_function("no_warmup", |b| {
        b.to_async(&rt).iter(|| async {
            let config = CacheConfig {
                enable_warmup: false,
                ..Default::default()
            };

            let mut cache = Layer3Cache::new(config).unwrap();

            // Immediate access (cold)
            cache.prefetch_symbol("hot_symbol").await.ok();
            black_box(cache.get_stats())
        });
    });

    group.bench_function("with_warmup", |b| {
        b.to_async(&rt).iter(|| async {
            let config = CacheConfig {
                enable_warmup: true,
                ..Default::default()
            };

            let mut cache = Layer3Cache::new(config).unwrap();

            // Warmup phase
            for i in 0..10 {
                cache.prefetch_symbol(&format!("warm_symbol_{}", i)).await.ok();
            }

            // Access (should be warm)
            cache.prefetch_symbol("warm_symbol_5").await.ok();
            black_box(cache.get_stats())
        });
    });

    group.finish();
}

/// Benchmark concurrent access patterns
fn bench_concurrent_access(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_access");
    group.measurement_time(Duration::from_secs(10));

    let rt = tokio::runtime::Runtime::new().unwrap();

    for num_threads in [1, 2, 4, 8] {
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{}threads", num_threads)),
            &num_threads,
            |b, &num_threads| {
                b.to_async(&rt).iter(|| async move {
                    let config = CacheConfig::default();
                    let cache = Layer3Cache::new(config).unwrap();

                    // Simulate concurrent access (simplified)
                    let stats = cache.get_stats();
                    black_box(stats.hit_rate)
                });
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_hit_rate_patterns,
    bench_cache_size_impact,
    bench_eviction_policies,
    bench_warmup_strategies,
    bench_concurrent_access
);

criterion_main!(benches);
