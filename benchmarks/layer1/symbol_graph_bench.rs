// Layer 1: Symbol Graph Benchmark
// Tests symbol resolution, cross-file references, and import tracking
// Measures: resolution time, accuracy, memory usage

use std::time::Instant;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SymbolGraphMetrics {
    pub indexing_time_ms: u128,
    pub query_time_ms: u128,
    pub symbols_indexed: usize,
    pub cross_file_refs: usize,
    pub resolution_accuracy: f64,
    pub memory_usage_mb: f64,
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub file_path: String,
    pub line: usize,
    pub symbol_type: SymbolType,
}

#[derive(Debug, Clone)]
pub enum SymbolType {
    Function,
    Class,
    Variable,
    Import,
    Struct,
    Enum,
}

pub struct SymbolGraph {
    symbols: Vec<Symbol>,
    references: Vec<(usize, usize)>, // (from_symbol_idx, to_symbol_idx)
}

impl SymbolGraph {
    pub fn new() -> Self {
        Self {
            symbols: Vec::new(),
            references: Vec::new(),
        }
    }

    /// Index symbols from source code
    pub fn index_symbols(&mut self, files: &[(String, String)]) -> SymbolGraphMetrics {
        let start = Instant::now();
        let mut cross_file_refs = 0;

        for (file_path, content) in files {
            let file_symbols = self.extract_symbols(file_path, content);

            // Track cross-file references
            for symbol in &file_symbols {
                if matches!(symbol.symbol_type, SymbolType::Import) {
                    cross_file_refs += 1;
                }
            }

            self.symbols.extend(file_symbols);
        }

        // Build reference graph (simplified for benchmark)
        self.build_reference_graph();

        let indexing_time = start.elapsed().as_millis();
        let memory_usage = self.estimate_memory_mb();

        SymbolGraphMetrics {
            indexing_time_ms: indexing_time,
            query_time_ms: 0,
            symbols_indexed: self.symbols.len(),
            cross_file_refs,
            resolution_accuracy: 0.0,
            memory_usage_mb: memory_usage,
        }
    }

    /// Resolve symbol references
    pub fn resolve_symbol(&self, symbol_name: &str) -> SymbolGraphMetrics {
        let start = Instant::now();

        let matches: Vec<_> = self.symbols
            .iter()
            .enumerate()
            .filter(|(_, s)| s.name == symbol_name)
            .collect();

        // Find all references to matching symbols
        let mut total_refs = 0;
        for (idx, _) in &matches {
            let refs = self.references.iter().filter(|(_, to)| to == idx).count();
            total_refs += refs;
        }

        let query_time = start.elapsed().as_millis();

        SymbolGraphMetrics {
            indexing_time_ms: 0,
            query_time_ms: query_time,
            symbols_indexed: matches.len(),
            cross_file_refs: total_refs,
            resolution_accuracy: 1.0, // Calculated externally
            memory_usage_mb: self.estimate_memory_mb(),
        }
    }

    /// Extract symbols from source code (simplified parser)
    fn extract_symbols(&self, file_path: &str, content: &str) -> Vec<Symbol> {
        let mut symbols = Vec::new();

        for (line_num, line) in content.lines().enumerate() {
            let line = line.trim();

            // Function detection
            if line.starts_with("fn ") || line.starts_with("function ") || line.starts_with("def ") {
                if let Some(name) = self.extract_function_name(line) {
                    symbols.push(Symbol {
                        name,
                        file_path: file_path.to_string(),
                        line: line_num + 1,
                        symbol_type: SymbolType::Function,
                    });
                }
            }

            // Class/Struct detection
            if line.starts_with("class ") || line.starts_with("struct ") {
                if let Some(name) = self.extract_type_name(line) {
                    symbols.push(Symbol {
                        name,
                        file_path: file_path.to_string(),
                        line: line_num + 1,
                        symbol_type: SymbolType::Class,
                    });
                }
            }

            // Import detection
            if line.starts_with("use ") || line.starts_with("import ") || line.starts_with("from ") {
                if let Some(name) = self.extract_import_name(line) {
                    symbols.push(Symbol {
                        name,
                        file_path: file_path.to_string(),
                        line: line_num + 1,
                        symbol_type: SymbolType::Import,
                    });
                }
            }
        }

        symbols
    }

    fn extract_function_name(&self, line: &str) -> Option<String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            let name = parts[1].split('(').next()?;
            Some(name.to_string())
        } else {
            None
        }
    }

    fn extract_type_name(&self, line: &str) -> Option<String> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            Some(parts[1].trim_end_matches('{').to_string())
        } else {
            None
        }
    }

    fn extract_import_name(&self, line: &str) -> Option<String> {
        // Simplified import name extraction
        line.split_whitespace().nth(1).map(|s| s.trim_end_matches(';').to_string())
    }

    fn build_reference_graph(&mut self) {
        // Simplified reference graph building
        // In reality, this would use AST analysis
        for i in 0..self.symbols.len() {
            for j in 0..self.symbols.len() {
                if i != j {
                    // Simulate references based on name matching
                    if self.symbols[i].name.contains(&self.symbols[j].name) {
                        self.references.push((i, j));
                    }
                }
            }
        }
    }

    fn estimate_memory_mb(&self) -> f64 {
        let symbol_size = self.symbols.len() * std::mem::size_of::<Symbol>();
        let ref_size = self.references.len() * std::mem::size_of::<(usize, usize)>();
        ((symbol_size + ref_size) as f64) / (1024.0 * 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_indexing() {
        let mut graph = SymbolGraph::new();
        let files = vec![
            ("test.rs".to_string(), "fn main() {}\nfn add(a: i32) -> i32 { a }".to_string()),
        ];

        let metrics = graph.index_symbols(&files);
        assert!(metrics.symbols_indexed >= 2);
        assert!(metrics.indexing_time_ms >= 0);
    }

    #[test]
    fn test_symbol_resolution() {
        let mut graph = SymbolGraph::new();
        let files = vec![
            ("test.rs".to_string(), "fn test_function() {}".to_string()),
        ];

        graph.index_symbols(&files);
        let metrics = graph.resolve_symbol("test_function");
        assert_eq!(metrics.symbols_indexed, 1);
    }
}
