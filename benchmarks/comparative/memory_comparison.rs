// Memory Comparison Benchmark
// Compares memory usage between different indexing methods
// Measures: peak memory, average memory, memory efficiency (results/MB)

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MemoryMetrics {
    pub method: String,
    pub peak_memory_mb: f64,
    pub average_memory_mb: f64,
    pub index_size_mb: f64,
    pub memory_efficiency: f64, // symbols per MB
    pub compression_ratio: f64,
}

pub struct MemoryComparator {
    baseline_size_mb: f64,
}

impl MemoryComparator {
    pub fn new(baseline_size_mb: f64) -> Self {
        Self { baseline_size_mb }
    }

    /// Measure memory usage for indexing
    pub fn measure_indexing(
        &self,
        method: &str,
        source_files_size_mb: f64,
        index_size_mb: f64,
        symbols_indexed: usize,
    ) -> MemoryMetrics {
        let compression_ratio = if index_size_mb > 0.0 {
            source_files_size_mb / index_size_mb
        } else {
            0.0
        };

        let memory_efficiency = if index_size_mb > 0.0 {
            symbols_indexed as f64 / index_size_mb
        } else {
            0.0
        };

        MemoryMetrics {
            method: method.to_string(),
            peak_memory_mb: index_size_mb * 1.5, // Estimate peak during indexing
            average_memory_mb: index_size_mb,
            index_size_mb,
            memory_efficiency,
            compression_ratio,
        }
    }

    /// Estimate RAG memory usage (embeddings + chunks)
    pub fn estimate_rag_memory(
        &self,
        source_size_mb: f64,
        chunk_size: usize,
        embedding_dim: usize,
    ) -> MemoryMetrics {
        // Estimate chunks
        let chars_per_chunk = chunk_size * 80; // ~80 chars per line
        let total_chunks = (source_size_mb * 1024.0 * 1024.0) / chars_per_chunk as f64;

        // Memory for embeddings (float32)
        let embedding_size_mb = (total_chunks * embedding_dim as f64 * 4.0) / (1024.0 * 1024.0);

        // Memory for text storage
        let text_storage_mb = source_size_mb;

        let total_memory = embedding_size_mb + text_storage_mb;
        let symbols = total_chunks as usize;

        MemoryMetrics {
            method: "RAG".to_string(),
            peak_memory_mb: total_memory * 1.3,
            average_memory_mb: total_memory,
            index_size_mb: total_memory,
            memory_efficiency: symbols as f64 / total_memory,
            compression_ratio: source_size_mb / total_memory,
        }
    }

    /// Estimate AST-Graph memory usage
    pub fn estimate_ast_graph_memory(
        &self,
        source_size_mb: f64,
        nodes_count: usize,
        edges_count: usize,
    ) -> MemoryMetrics {
        // Memory for AST nodes (estimate ~100 bytes per node)
        let nodes_mb = (nodes_count * 100) as f64 / (1024.0 * 1024.0);

        // Memory for edges (estimate ~24 bytes per edge: 2 usizes + metadata)
        let edges_mb = (edges_count * 24) as f64 / (1024.0 * 1024.0);

        // Symbol table overhead (~10% of nodes)
        let symbol_table_mb = nodes_mb * 0.1;

        let total_memory = nodes_mb + edges_mb + symbol_table_mb;

        MemoryMetrics {
            method: "AST-Graph".to_string(),
            peak_memory_mb: total_memory * 1.2,
            average_memory_mb: total_memory,
            index_size_mb: total_memory,
            memory_efficiency: nodes_count as f64 / total_memory,
            compression_ratio: source_size_mb / total_memory,
        }
    }

    /// Estimate grep memory usage (minimal - just file content)
    pub fn estimate_grep_memory(&self, source_size_mb: f64) -> MemoryMetrics {
        MemoryMetrics {
            method: "Grep".to_string(),
            peak_memory_mb: source_size_mb * 0.1, // Processes line by line
            average_memory_mb: source_size_mb * 0.05,
            index_size_mb: 0.0, // No index
            memory_efficiency: f64::INFINITY, // No index needed
            compression_ratio: f64::INFINITY,
        }
    }

    /// Estimate ctags memory usage
    pub fn estimate_ctags_memory(
        &self,
        source_size_mb: f64,
        symbols_count: usize,
    ) -> MemoryMetrics {
        // CTags index is typically very compact
        let index_size_mb = (symbols_count * 100) as f64 / (1024.0 * 1024.0); // ~100 bytes per symbol

        MemoryMetrics {
            method: "CTags".to_string(),
            peak_memory_mb: index_size_mb * 1.1,
            average_memory_mb: index_size_mb,
            index_size_mb,
            memory_efficiency: symbols_count as f64 / index_size_mb,
            compression_ratio: source_size_mb / index_size_mb,
        }
    }

    /// Generate comparison report
    pub fn generate_report(&self, metrics: &[MemoryMetrics]) -> String {
        let mut report = String::from("# Memory Usage Comparison Report\n\n");
        report.push_str("| Method | Peak (MB) | Avg (MB) | Index (MB) | Efficiency (sym/MB) | Compression |\n");
        report.push_str("|--------|-----------|----------|------------|---------------------|-------------|\n");

        for metric in metrics {
            let efficiency_str = if metric.memory_efficiency.is_infinite() {
                "∞".to_string()
            } else {
                format!("{:.0}", metric.memory_efficiency)
            };

            let compression_str = if metric.compression_ratio.is_infinite() {
                "∞".to_string()
            } else {
                format!("{:.2}x", metric.compression_ratio)
            };

            report.push_str(&format!(
                "| {} | {:.2} | {:.2} | {:.2} | {} | {} |\n",
                metric.method,
                metric.peak_memory_mb,
                metric.average_memory_mb,
                metric.index_size_mb,
                efficiency_str,
                compression_str,
            ));
        }

        // Find most memory-efficient method
        if let Some(best) = metrics.iter().min_by(|a, b| {
            a.average_memory_mb.partial_cmp(&b.average_memory_mb).unwrap()
        }) {
            report.push_str(&format!(
                "\n**Most Efficient**: {} ({:.2} MB average)\n",
                best.method, best.average_memory_mb
            ));

            // Calculate memory savings
            report.push_str("\n### Memory Savings\n\n");
            for metric in metrics {
                if metric.method != best.method && metric.average_memory_mb > 0.0 {
                    let savings_percent = ((metric.average_memory_mb - best.average_memory_mb)
                        / metric.average_memory_mb) * 100.0;
                    report.push_str(&format!(
                        "- {} uses **{:.1}% less memory** than {}\n",
                        best.method, savings_percent, metric.method
                    ));
                }
            }
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rag_memory_estimation() {
        let comparator = MemoryComparator::new(100.0);
        let metrics = comparator.estimate_rag_memory(10.0, 50, 384);

        assert!(metrics.index_size_mb > 0.0);
        assert!(metrics.memory_efficiency > 0.0);
    }

    #[test]
    fn test_ast_graph_memory_estimation() {
        let comparator = MemoryComparator::new(100.0);
        let metrics = comparator.estimate_ast_graph_memory(10.0, 10000, 15000);

        assert!(metrics.index_size_mb > 0.0);
        assert!(metrics.compression_ratio > 0.0);
    }

    #[test]
    fn test_comparison_report() {
        let comparator = MemoryComparator::new(100.0);
        let metrics = vec![
            comparator.estimate_ast_graph_memory(10.0, 10000, 15000),
            comparator.estimate_rag_memory(10.0, 50, 384),
            comparator.estimate_ctags_memory(10.0, 5000),
        ];

        let report = comparator.generate_report(&metrics);
        assert!(report.contains("Most Efficient"));
        assert!(report.contains("Memory Savings"));
    }
}
