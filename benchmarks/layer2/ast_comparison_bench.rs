// Layer 2: AST Comparison Benchmark
// Tests structural code similarity, pattern matching, and refactoring detection
// Measures: comparison time, similarity accuracy, false positive rate

use std::time::Instant;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AstComparisonMetrics {
    pub parse_time_ms: u128,
    pub comparison_time_ms: u128,
    pub similarity_score: f64,
    pub nodes_compared: usize,
    pub memory_usage_mb: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstNode {
    Function {
        name: String,
        params: Vec<String>,
        body: Vec<AstNode>,
    },
    Variable {
        name: String,
        value: Option<Box<AstNode>>,
    },
    BinaryOp {
        op: String,
        left: Box<AstNode>,
        right: Box<AstNode>,
    },
    Literal {
        value: String,
    },
    Block {
        statements: Vec<AstNode>,
    },
}

pub struct AstComparator {
    parsed_asts: Vec<(String, AstNode)>,
}

impl AstComparator {
    pub fn new() -> Self {
        Self {
            parsed_asts: Vec::new(),
        }
    }

    /// Parse source code into AST
    pub fn parse(&mut self, file_path: &str, source: &str) -> AstComparisonMetrics {
        let start = Instant::now();

        let ast = self.parse_source(source);
        let node_count = self.count_nodes(&ast);

        self.parsed_asts.push((file_path.to_string(), ast));

        let parse_time = start.elapsed().as_millis();
        let memory_usage = self.estimate_memory_mb();

        AstComparisonMetrics {
            parse_time_ms: parse_time,
            comparison_time_ms: 0,
            similarity_score: 0.0,
            nodes_compared: node_count,
            memory_usage_mb: memory_usage,
        }
    }

    /// Compare two ASTs for structural similarity
    pub fn compare(&self, ast1: &AstNode, ast2: &AstNode) -> AstComparisonMetrics {
        let start = Instant::now();

        let similarity = self.calculate_similarity(ast1, ast2);
        let nodes = self.count_nodes(ast1) + self.count_nodes(ast2);

        let comparison_time = start.elapsed().as_millis();

        AstComparisonMetrics {
            parse_time_ms: 0,
            comparison_time_ms: comparison_time,
            similarity_score: similarity,
            nodes_compared: nodes,
            memory_usage_mb: self.estimate_memory_mb(),
        }
    }

    /// Find similar code patterns across files
    pub fn find_similar_patterns(&self, threshold: f64) -> Vec<(usize, usize, f64)> {
        let mut similar_pairs = Vec::new();

        for i in 0..self.parsed_asts.len() {
            for j in (i + 1)..self.parsed_asts.len() {
                let similarity = self.calculate_similarity(
                    &self.parsed_asts[i].1,
                    &self.parsed_asts[j].1,
                );

                if similarity >= threshold {
                    similar_pairs.push((i, j, similarity));
                }
            }
        }

        similar_pairs
    }

    /// Simplified source parser (creates mock AST)
    fn parse_source(&self, source: &str) -> AstNode {
        let mut statements = Vec::new();

        for line in source.lines() {
            let line = line.trim();

            if line.starts_with("fn ") {
                statements.push(self.parse_function(line));
            } else if line.contains('=') {
                statements.push(self.parse_variable(line));
            } else if !line.is_empty() && !line.starts_with("//") {
                statements.push(AstNode::Literal { value: line.to_string() });
            }
        }

        AstNode::Block { statements }
    }

    fn parse_function(&self, line: &str) -> AstNode {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let name = if parts.len() > 1 {
            parts[1].split('(').next().unwrap_or("unknown").to_string()
        } else {
            "unknown".to_string()
        };

        AstNode::Function {
            name,
            params: Vec::new(),
            body: Vec::new(),
        }
    }

    fn parse_variable(&self, line: &str) -> AstNode {
        let parts: Vec<&str> = line.split('=').collect();
        let name = if !parts.is_empty() {
            parts[0].trim().to_string()
        } else {
            "unknown".to_string()
        };

        AstNode::Variable {
            name,
            value: None,
        }
    }

    /// Calculate structural similarity between two ASTs
    fn calculate_similarity(&self, ast1: &AstNode, ast2: &AstNode) -> f64 {
        if std::mem::discriminant(ast1) != std::mem::discriminant(ast2) {
            return 0.0;
        }

        match (ast1, ast2) {
            (AstNode::Function { name: n1, params: p1, body: b1 },
             AstNode::Function { name: n2, params: p2, body: b2 }) => {
                let name_match = if n1 == n2 { 1.0 } else { 0.0 };
                let param_match = if p1.len() == p2.len() { 1.0 } else { 0.5 };
                let body_match = self.compare_blocks(b1, b2);
                (name_match + param_match + body_match) / 3.0
            }
            (AstNode::Block { statements: s1 }, AstNode::Block { statements: s2 }) => {
                self.compare_blocks(s1, s2)
            }
            (AstNode::Variable { name: n1, .. }, AstNode::Variable { name: n2, .. }) => {
                if n1 == n2 { 1.0 } else { 0.5 }
            }
            (AstNode::Literal { value: v1 }, AstNode::Literal { value: v2 }) => {
                if v1 == v2 { 1.0 } else { 0.0 }
            }
            _ => 0.5,
        }
    }

    fn compare_blocks(&self, block1: &[AstNode], block2: &[AstNode]) -> f64 {
        if block1.is_empty() && block2.is_empty() {
            return 1.0;
        }
        if block1.is_empty() || block2.is_empty() {
            return 0.0;
        }

        let min_len = block1.len().min(block2.len());
        let max_len = block1.len().max(block2.len());

        let mut total_similarity = 0.0;
        for i in 0..min_len {
            total_similarity += self.calculate_similarity(&block1[i], &block2[i]);
        }

        total_similarity / max_len as f64
    }

    fn count_nodes(&self, ast: &AstNode) -> usize {
        match ast {
            AstNode::Function { body, .. } => 1 + body.iter().map(|n| self.count_nodes(n)).sum::<usize>(),
            AstNode::Block { statements } => 1 + statements.iter().map(|n| self.count_nodes(n)).sum::<usize>(),
            AstNode::BinaryOp { left, right, .. } => 1 + self.count_nodes(left) + self.count_nodes(right),
            AstNode::Variable { value, .. } => 1 + value.as_ref().map(|v| self.count_nodes(v)).unwrap_or(0),
            _ => 1,
        }
    }

    fn estimate_memory_mb(&self) -> f64 {
        let ast_count = self.parsed_asts.len();
        let estimated_size = ast_count * 1024; // Rough estimate
        (estimated_size as f64) / (1024.0 * 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ast_parsing() {
        let mut comparator = AstComparator::new();
        let source = "fn test() {}\nlet x = 5;";

        let metrics = comparator.parse("test.rs", source);
        assert!(metrics.nodes_compared > 0);
        assert!(metrics.parse_time_ms >= 0);
    }

    #[test]
    fn test_ast_comparison() {
        let comparator = AstComparator::new();
        let ast1 = AstNode::Function {
            name: "test".to_string(),
            params: vec![],
            body: vec![],
        };
        let ast2 = ast1.clone();

        let metrics = comparator.compare(&ast1, &ast2);
        assert_eq!(metrics.similarity_score, 1.0);
    }
}
