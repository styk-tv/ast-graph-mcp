// Symbol graph module

use crate::error::Result;
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::HashMap;

/// Symbol dependency graph
pub struct SymbolGraph {
    graph: DiGraph<String, ()>,
    symbol_map: HashMap<String, NodeIndex>,
}

impl SymbolGraph {
    pub fn new() -> Self {
        Self {
            graph: DiGraph::new(),
            symbol_map: HashMap::new(),
        }
    }

    /// Add a symbol to the graph
    pub fn add_symbol(&mut self, symbol: String) -> NodeIndex {
        if let Some(&idx) = self.symbol_map.get(&symbol) {
            return idx;
        }

        let idx = self.graph.add_node(symbol.clone());
        self.symbol_map.insert(symbol, idx);
        idx
    }

    /// Add a dependency edge
    pub fn add_dependency(&mut self, from: &str, to: &str) {
        let from_idx = self.add_symbol(from.to_string());
        let to_idx = self.add_symbol(to.to_string());
        self.graph.add_edge(from_idx, to_idx, ());
    }

    /// Get direct dependencies of a symbol
    pub fn get_dependencies(&self, symbol: &str) -> Vec<String> {
        if let Some(&idx) = self.symbol_map.get(symbol) {
            self.graph
                .neighbors(idx)
                .map(|n| self.graph[n].clone())
                .collect()
        } else {
            vec![]
        }
    }

    /// Get all symbols that depend on this symbol
    pub fn get_dependents(&self, symbol: &str) -> Vec<String> {
        if let Some(&idx) = self.symbol_map.get(symbol) {
            self.graph
                .neighbors_directed(idx, petgraph::Direction::Incoming)
                .map(|n| self.graph[n].clone())
                .collect()
        } else {
            vec![]
        }
    }

    /// Calculate blast radius for a symbol change
    pub fn calculate_blast_radius(&self, symbol: &str) -> usize {
        self.get_dependents(symbol).len()
    }
}
