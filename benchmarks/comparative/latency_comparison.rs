// Latency Comparison Benchmark
// Compares query latency between different methods
// Measures: P50, P95, P99 latency, throughput

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LatencyMetrics {
    pub method: String,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub mean_ms: f64,
    pub throughput_qps: f64,
    pub total_queries: usize,
}

pub struct LatencyComparator {
    measurements: Vec<(String, Vec<Duration>)>,
}

impl LatencyComparator {
    pub fn new() -> Self {
        Self {
            measurements: Vec::new(),
        }
    }

    /// Record latency for a method
    pub fn record(&mut self, method: &str, latency: Duration) {
        if let Some(pos) = self.measurements.iter().position(|(m, _)| m == method) {
            self.measurements[pos].1.push(latency);
        } else {
            self.measurements.push((method.to_string(), vec![latency]));
        }
    }

    /// Benchmark a query operation
    pub fn benchmark_query<F>(&mut self, method: &str, mut query_fn: F) -> Duration
    where
        F: FnMut() -> (),
    {
        let start = Instant::now();
        query_fn();
        let latency = start.elapsed();
        self.record(method, latency);
        latency
    }

    /// Run multiple iterations and collect statistics
    pub fn benchmark_iterations<F>(
        &mut self,
        method: &str,
        iterations: usize,
        mut query_fn: F,
    ) -> LatencyMetrics
    where
        F: FnMut() -> (),
    {
        let start = Instant::now();

        for _ in 0..iterations {
            self.benchmark_query(method, &mut query_fn);
        }

        let total_duration = start.elapsed();
        self.calculate_metrics(method, total_duration)
    }

    /// Calculate percentile metrics
    pub fn calculate_metrics(&self, method: &str, total_duration: Duration) -> LatencyMetrics {
        let measurements = self.measurements
            .iter()
            .find(|(m, _)| m == method)
            .map(|(_, v)| v)
            .unwrap_or(&vec![]);

        if measurements.is_empty() {
            return LatencyMetrics {
                method: method.to_string(),
                p50_ms: 0.0,
                p95_ms: 0.0,
                p99_ms: 0.0,
                mean_ms: 0.0,
                throughput_qps: 0.0,
                total_queries: 0,
            };
        }

        let mut sorted: Vec<_> = measurements.iter().map(|d| d.as_millis()).collect();
        sorted.sort();

        let p50 = percentile(&sorted, 0.50);
        let p95 = percentile(&sorted, 0.95);
        let p99 = percentile(&sorted, 0.99);
        let mean: u128 = sorted.iter().sum::<u128>() / sorted.len() as u128;

        let throughput = if total_duration.as_secs_f64() > 0.0 {
            measurements.len() as f64 / total_duration.as_secs_f64()
        } else {
            0.0
        };

        LatencyMetrics {
            method: method.to_string(),
            p50_ms: p50 as f64,
            p95_ms: p95 as f64,
            p99_ms: p99 as f64,
            mean_ms: mean as f64,
            throughput_qps: throughput,
            total_queries: measurements.len(),
        }
    }

    /// Compare multiple methods
    pub fn compare_all(&self) -> Vec<LatencyMetrics> {
        self.measurements
            .iter()
            .map(|(method, _)| {
                let total_duration = Duration::from_secs(1); // Normalized
                self.calculate_metrics(method, total_duration)
            })
            .collect()
    }

    /// Generate comparison report
    pub fn generate_report(&self, metrics: &[LatencyMetrics]) -> String {
        let mut report = String::from("# Latency Comparison Report\n\n");
        report.push_str("| Method | Mean (ms) | P50 (ms) | P95 (ms) | P99 (ms) | Throughput (QPS) |\n");
        report.push_str("|--------|-----------|----------|----------|----------|------------------|\n");

        for metric in metrics {
            report.push_str(&format!(
                "| {} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} |\n",
                metric.method,
                metric.mean_ms,
                metric.p50_ms,
                metric.p95_ms,
                metric.p99_ms,
                metric.throughput_qps,
            ));
        }

        // Find fastest method
        if let Some(fastest) = metrics.iter().min_by(|a, b| {
            a.mean_ms.partial_cmp(&b.mean_ms).unwrap()
        }) {
            report.push_str(&format!(
                "\n**Fastest**: {} (Mean: {:.2}ms)\n",
                fastest.method, fastest.mean_ms
            ));

            // Calculate speedup vs others
            report.push_str("\n### Speedup Comparison\n\n");
            for metric in metrics {
                if metric.method != fastest.method {
                    let speedup = metric.mean_ms / fastest.mean_ms;
                    report.push_str(&format!(
                        "- {} is **{:.2}x faster** than {}\n",
                        fastest.method, speedup, metric.method
                    ));
                }
            }
        }

        report
    }
}

fn percentile(sorted: &[u128], p: f64) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() as f64 - 1.0) * p) as usize;
    sorted[idx]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn test_latency_recording() {
        let mut comparator = LatencyComparator::new();

        comparator.benchmark_query("test_method", || {
            thread::sleep(Duration::from_millis(10));
        });

        let metrics = comparator.calculate_metrics("test_method", Duration::from_millis(10));
        assert!(metrics.mean_ms >= 10.0);
    }

    #[test]
    fn test_percentile_calculation() {
        let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        assert_eq!(percentile(&data, 0.50), 5);
        assert_eq!(percentile(&data, 0.95), 10);
    }

    #[test]
    fn test_comparison_report() {
        let metrics = vec![
            LatencyMetrics {
                method: "AST-Graph".to_string(),
                p50_ms: 5.0,
                p95_ms: 10.0,
                p99_ms: 15.0,
                mean_ms: 6.0,
                throughput_qps: 166.67,
                total_queries: 1000,
            },
            LatencyMetrics {
                method: "RAG".to_string(),
                p50_ms: 50.0,
                p95_ms: 100.0,
                p99_ms: 150.0,
                mean_ms: 60.0,
                throughput_qps: 16.67,
                total_queries: 1000,
            },
        ];

        let comparator = LatencyComparator::new();
        let report = comparator.generate_report(&metrics);

        assert!(report.contains("Fastest"));
        assert!(report.contains("10.00x faster"));
    }
}
