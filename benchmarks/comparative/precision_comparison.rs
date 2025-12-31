// Precision Comparison Benchmark
// Compares precision/recall between RAG, grep, ctags, and AST-Graph-MCP
// Measures: precision, recall, F1 score for different query types

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PrecisionMetrics {
    pub method: String,
    pub precision: f64,
    pub recall: f64,
    pub f1_score: f64,
    pub true_positives: usize,
    pub false_positives: usize,
    pub false_negatives: usize,
}

#[derive(Debug, Clone)]
pub struct QueryResult {
    pub file_path: String,
    pub line_number: usize,
    pub confidence: f64,
}

#[derive(Debug)]
pub struct GroundTruth {
    pub relevant_results: Vec<(String, usize)>, // (file_path, line_number)
}

pub struct PrecisionComparator {
    ground_truth_cache: HashMap<String, GroundTruth>,
}

impl PrecisionComparator {
    pub fn new() -> Self {
        Self {
            ground_truth_cache: HashMap::new(),
        }
    }

    /// Add ground truth for a query
    pub fn add_ground_truth(&mut self, query: &str, relevant: Vec<(String, usize)>) {
        self.ground_truth_cache.insert(
            query.to_string(),
            GroundTruth {
                relevant_results: relevant,
            },
        );
    }

    /// Evaluate precision and recall for a method's results
    pub fn evaluate(
        &self,
        method: &str,
        query: &str,
        results: Vec<QueryResult>,
    ) -> PrecisionMetrics {
        let ground_truth = self.ground_truth_cache.get(query);

        if ground_truth.is_none() {
            return PrecisionMetrics {
                method: method.to_string(),
                precision: 0.0,
                recall: 0.0,
                f1_score: 0.0,
                true_positives: 0,
                false_positives: 0,
                false_negatives: 0,
            };
        }

        let ground_truth = ground_truth.unwrap();
        let relevant_set: std::collections::HashSet<_> = ground_truth
            .relevant_results
            .iter()
            .map(|(f, l)| (f.clone(), *l))
            .collect();

        let result_set: std::collections::HashSet<_> = results
            .iter()
            .map(|r| (r.file_path.clone(), r.line_number))
            .collect();

        let true_positives = result_set.intersection(&relevant_set).count();
        let false_positives = result_set.difference(&relevant_set).count();
        let false_negatives = relevant_set.difference(&result_set).count();

        let precision = if result_set.is_empty() {
            0.0
        } else {
            true_positives as f64 / result_set.len() as f64
        };

        let recall = if relevant_set.is_empty() {
            0.0
        } else {
            true_positives as f64 / relevant_set.len() as f64
        };

        let f1_score = if precision + recall > 0.0 {
            2.0 * (precision * recall) / (precision + recall)
        } else {
            0.0
        };

        PrecisionMetrics {
            method: method.to_string(),
            precision,
            recall,
            f1_score,
            true_positives,
            false_positives,
            false_negatives,
        }
    }

    /// Compare multiple methods on same queries
    pub fn compare_methods(
        &self,
        query: &str,
        results_by_method: HashMap<String, Vec<QueryResult>>,
    ) -> Vec<PrecisionMetrics> {
        results_by_method
            .iter()
            .map(|(method, results)| self.evaluate(method, query, results.clone()))
            .collect()
    }

    /// Generate comparison report
    pub fn generate_report(&self, all_metrics: &[PrecisionMetrics]) -> String {
        let mut report = String::from("# Precision/Recall Comparison Report\n\n");
        report.push_str("| Method | Precision | Recall | F1 Score | TP | FP | FN |\n");
        report.push_str("|--------|-----------|--------|----------|----|----|----|\n");

        for metric in all_metrics {
            report.push_str(&format!(
                "| {} | {:.3} | {:.3} | {:.3} | {} | {} | {} |\n",
                metric.method,
                metric.precision,
                metric.recall,
                metric.f1_score,
                metric.true_positives,
                metric.false_positives,
                metric.false_negatives,
            ));
        }

        // Find best method
        if let Some(best) = all_metrics.iter().max_by(|a, b| {
            a.f1_score.partial_cmp(&b.f1_score).unwrap()
        }) {
            report.push_str(&format!("\n**Winner**: {} (F1: {:.3})\n", best.method, best.f1_score));
        }

        report
    }

    /// Load standard test queries with ground truth
    pub fn load_standard_queries(&mut self) {
        // Query 1: Find function definition
        self.add_ground_truth(
            "find function 'parse_ast'",
            vec![
                ("src/parser.rs".to_string(), 45),
            ],
        );

        // Query 2: Find all imports of a module
        self.add_ground_truth(
            "find imports of 'serde'",
            vec![
                ("src/main.rs".to_string(), 1),
                ("src/lib.rs".to_string(), 3),
                ("src/utils.rs".to_string(), 2),
            ],
        );

        // Query 3: Find struct definition
        self.add_ground_truth(
            "find struct 'AstNode'",
            vec![
                ("src/ast.rs".to_string(), 12),
            ],
        );

        // Query 4: Find all references to a function
        self.add_ground_truth(
            "find references to 'calculate_similarity'",
            vec![
                ("src/comparator.rs".to_string(), 34),
                ("src/comparator.rs".to_string(), 67),
                ("src/benchmark.rs".to_string(), 89),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_precision_calculation() {
        let mut comparator = PrecisionComparator::new();
        comparator.add_ground_truth(
            "test_query",
            vec![
                ("file1.rs".to_string(), 10),
                ("file2.rs".to_string(), 20),
            ],
        );

        let results = vec![
            QueryResult {
                file_path: "file1.rs".to_string(),
                line_number: 10,
                confidence: 0.9,
            },
            QueryResult {
                file_path: "file3.rs".to_string(),
                line_number: 30,
                confidence: 0.8,
            },
        ];

        let metrics = comparator.evaluate("test_method", "test_query", results);
        assert_eq!(metrics.true_positives, 1);
        assert_eq!(metrics.false_positives, 1);
        assert_eq!(metrics.false_negatives, 1);
        assert_eq!(metrics.precision, 0.5);
        assert_eq!(metrics.recall, 0.5);
    }

    #[test]
    fn test_comparison_report() {
        let metrics = vec![
            PrecisionMetrics {
                method: "AST-Graph".to_string(),
                precision: 0.95,
                recall: 0.92,
                f1_score: 0.935,
                true_positives: 19,
                false_positives: 1,
                false_negatives: 2,
            },
            PrecisionMetrics {
                method: "RAG".to_string(),
                precision: 0.75,
                recall: 0.85,
                f1_score: 0.80,
                true_positives: 17,
                false_positives: 6,
                false_negatives: 3,
            },
        ];

        let comparator = PrecisionComparator::new();
        let report = comparator.generate_report(&metrics);

        assert!(report.contains("AST-Graph"));
        assert!(report.contains("RAG"));
        assert!(report.contains("Winner"));
    }
}
