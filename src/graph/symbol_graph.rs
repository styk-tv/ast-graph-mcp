//! Symbol graph implementation using Petgraph and Sled persistence

use super::types::*;
use super::persistence::GraphPersistence;
use crate::error::{Error, Result};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use petgraph::Direction;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tracing::{debug, info, warn};

/// Core symbol graph structure
pub struct SymbolGraph {
    /// Directed graph storing symbols and dependencies
    graph: DiGraph<SymbolNode, DependencyEdge, u32>,

    /// Fast lookup: symbol name -> node index
    symbol_index: HashMap<String, SymbolId>,

    /// Fast lookup: file path -> symbol IDs
    file_index: HashMap<PathBuf, HashSet<SymbolId>>,

    /// Persistence layer
    persistence: GraphPersistence,

    /// Statistics
    stats: GraphStats,
}

#[derive(Debug, Default, Clone)]
pub struct GraphStats {
    pub total_symbols: usize,
    pub total_edges: usize,
    pub symbols_by_kind: HashMap<SymbolKind, usize>,
    pub edges_by_kind: HashMap<EdgeKind, usize>,
}

impl SymbolGraph {
    /// Create a new symbol graph with persistence
    pub fn new(db_path: impl AsRef<Path>) -> Result<Self> {
        info!("Initializing symbol graph at {:?}", db_path.as_ref());

        Ok(Self {
            graph: DiGraph::new(),
            symbol_index: HashMap::new(),
            file_index: HashMap::new(),
            persistence: GraphPersistence::new(db_path)?,
            stats: GraphStats::default(),
        })
    }

    /// Add a symbol to the graph
    pub fn add_symbol(&mut self, symbol: SymbolNode) -> Result<SymbolId> {
        // Check if symbol already exists
        if let Some(&existing_id) = self.symbol_index.get(&symbol.name) {
            debug!("Updating existing symbol: {}", symbol.name);
            self.graph[existing_id] = symbol.clone();
            return Ok(existing_id);
        }

        // Add new symbol
        let symbol_id = self.graph.add_node(symbol.clone());

        // Update indices
        self.symbol_index.insert(symbol.name.clone(), symbol_id);
        self.file_index
            .entry(symbol.location.file.clone())
            .or_insert_with(HashSet::new)
            .insert(symbol_id);

        // Update stats
        self.stats.total_symbols += 1;
        *self.stats.symbols_by_kind.entry(symbol.kind).or_insert(0) += 1;

        info!("Added symbol: {} (id: {:?})", symbol.name, symbol_id);
        Ok(symbol_id)
    }

    /// Add a dependency edge between symbols
    pub fn add_dependency(
        &mut self,
        from: SymbolId,
        to: SymbolId,
        edge: DependencyEdge,
    ) -> Result<()> {
        // Validate node indices
        if !self.graph.contains_node(from) {
            return Err(Error::InvalidSymbolId(from.index() as u32));
        }
        if !self.graph.contains_node(to) {
            return Err(Error::InvalidSymbolId(to.index() as u32));
        }

        // Check for self-loops (optional: might be valid in some cases)
        if from == to {
            debug!("Self-loop detected for symbol {:?}", from);
        }

        // Add edge
        self.graph.add_edge(from, to, edge.clone());

        // Update stats
        self.stats.total_edges += 1;
        *self.stats.edges_by_kind.entry(edge.kind).or_insert(0) += 1;

        debug!(
            "Added edge: {:?} --[{:?}]--> {:?}",
            from, edge.kind, to
        );
        Ok(())
    }

    /// Find all symbols that depend on the given symbol
    pub fn find_dependents(&self, symbol_id: SymbolId) -> Result<Vec<SymbolId>> {
        if !self.graph.contains_node(symbol_id) {
            return Err(Error::InvalidSymbolId(symbol_id.index() as u32));
        }

        // Get incoming edges (who depends on this symbol)
        let dependents: Vec<SymbolId> = self
            .graph
            .edges_directed(symbol_id, Direction::Incoming)
            .map(|edge| edge.source())
            .collect();

        debug!(
            "Found {} dependents for symbol {:?}",
            dependents.len(),
            symbol_id
        );
        Ok(dependents)
    }

    /// Find all symbols that the given symbol depends on
    pub fn find_dependencies(&self, symbol_id: SymbolId) -> Result<Vec<SymbolId>> {
        if !self.graph.contains_node(symbol_id) {
            return Err(Error::InvalidSymbolId(symbol_id.index() as u32));
        }

        // Get outgoing edges (what this symbol depends on)
        let dependencies: Vec<SymbolId> = self
            .graph
            .edges_directed(symbol_id, Direction::Outgoing)
            .map(|edge| edge.target())
            .collect();

        debug!(
            "Found {} dependencies for symbol {:?}",
            dependencies.len(),
            symbol_id
        );
        Ok(dependencies)
    }

    /// Get symbol by ID (O(1) access)
    pub fn get_symbol(&self, symbol_id: SymbolId) -> Result<&SymbolNode> {
        self.graph
            .node_weight(symbol_id)
            .ok_or_else(|| Error::InvalidSymbolId(symbol_id.index() as u32))
    }

    /// Get mutable symbol by ID
    pub fn get_symbol_mut(&mut self, symbol_id: SymbolId) -> Result<&mut SymbolNode> {
        self.graph
            .node_weight_mut(symbol_id)
            .ok_or_else(|| Error::InvalidSymbolId(symbol_id.index() as u32))
    }

    /// Find symbol by name (O(1) lookup)
    pub fn find_symbol_by_name(&self, name: &str) -> Option<SymbolId> {
        self.symbol_index.get(name).copied()
    }

    /// Find all symbols in a file (O(1) lookup)
    pub fn find_symbols_in_file(&self, file: &Path) -> Vec<SymbolId> {
        self.file_index
            .get(file)
            .map(|ids| ids.iter().copied().collect())
            .unwrap_or_default()
    }

    /// Query symbols with filter
    pub fn query_symbols(&self, filter: &SymbolFilter) -> Vec<SymbolId> {
        self.graph
            .node_indices()
            .filter(|&id| {
                if let Some(symbol) = self.graph.node_weight(id) {
                    filter.matches(symbol)
                } else {
                    false
                }
            })
            .collect()
    }

    /// Get edge between two symbols
    pub fn get_edge(&self, from: SymbolId, to: SymbolId) -> Option<&DependencyEdge> {
        self.graph
            .find_edge(from, to)
            .and_then(|edge_id| self.graph.edge_weight(edge_id))
    }

    /// Get all edges from a symbol
    pub fn get_outgoing_edges(&self, symbol_id: SymbolId) -> Vec<(SymbolId, &DependencyEdge)> {
        self.graph
            .edges_directed(symbol_id, Direction::Outgoing)
            .map(|edge| (edge.target(), edge.weight()))
            .collect()
    }

    /// Get all edges to a symbol
    pub fn get_incoming_edges(&self, symbol_id: SymbolId) -> Vec<(SymbolId, &DependencyEdge)> {
        self.graph
            .edges_directed(symbol_id, Direction::Incoming)
            .map(|edge| (edge.source(), edge.weight()))
            .collect()
    }

    /// Remove a symbol and its edges
    pub fn remove_symbol(&mut self, symbol_id: SymbolId) -> Result<SymbolNode> {
        let symbol = self.graph
            .remove_node(symbol_id)
            .ok_or_else(|| Error::InvalidSymbolId(symbol_id.index() as u32))?;

        // Update indices
        self.symbol_index.remove(&symbol.name);
        if let Some(file_symbols) = self.file_index.get_mut(&symbol.location.file) {
            file_symbols.remove(&symbol_id);
        }

        // Update stats
        self.stats.total_symbols = self.stats.total_symbols.saturating_sub(1);
        if let Some(count) = self.stats.symbols_by_kind.get_mut(&symbol.kind) {
            *count = count.saturating_sub(1);
        }

        info!("Removed symbol: {}", symbol.name);
        Ok(symbol)
    }

    /// Clear all symbols from a file (for incremental updates)
    pub fn clear_file(&mut self, file: &Path) -> Result<usize> {
        let symbol_ids = self.find_symbols_in_file(file);
        let count = symbol_ids.len();

        for symbol_id in symbol_ids {
            self.remove_symbol(symbol_id)?;
        }

        info!("Cleared {} symbols from file: {:?}", count, file);
        Ok(count)
    }

    /// Save graph to persistent storage
    pub fn save(&self) -> Result<()> {
        info!("Saving graph with {} symbols and {} edges",
              self.stats.total_symbols, self.stats.total_edges);
        self.persistence.save(&self.graph, &self.symbol_index)?;
        Ok(())
    }

    /// Load graph from persistent storage
    pub fn load(db_path: impl AsRef<Path>) -> Result<Self> {
        info!("Loading graph from {:?}", db_path.as_ref());
        let persistence = GraphPersistence::new(&db_path)?;
        let (graph, symbol_index) = persistence.load()?;

        // Rebuild file index
        let mut file_index: HashMap<PathBuf, HashSet<SymbolId>> = HashMap::new();
        for (idx, symbol) in graph.node_references() {
            file_index
                .entry(symbol.location.file.clone())
                .or_insert_with(HashSet::new)
                .insert(idx);
        }

        // Calculate stats
        let mut stats = GraphStats::default();
        stats.total_symbols = graph.node_count();
        stats.total_edges = graph.edge_count();

        for symbol in graph.node_weights() {
            *stats.symbols_by_kind.entry(symbol.kind).or_insert(0) += 1;
        }

        for edge in graph.edge_weights() {
            *stats.edges_by_kind.entry(edge.kind).or_insert(0) += 1;
        }

        info!("Loaded graph with {} symbols and {} edges",
              stats.total_symbols, stats.total_edges);

        Ok(Self {
            graph,
            symbol_index,
            file_index,
            persistence,
            stats,
        })
    }

    /// Get graph statistics
    pub fn stats(&self) -> &GraphStats {
        &self.stats
    }

    /// Get reference to underlying graph
    pub fn graph(&self) -> &DiGraph<SymbolNode, DependencyEdge, u32> {
        &self.graph
    }

    /// Check if graph is empty
    pub fn is_empty(&self) -> bool {
        self.graph.node_count() == 0
    }

    /// Get total number of symbols
    pub fn symbol_count(&self) -> usize {
        self.graph.node_count()
    }

    /// Get total number of edges
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_symbol(name: &str, kind: SymbolKind) -> SymbolNode {
        SymbolNode {
            name: name.to_string(),
            kind,
            location: SourceLocation {
                file: PathBuf::from("test.rs"),
                line: 1,
                column: 0,
                span_end: None,
            },
            visibility: Visibility::Public,
            generic_params: vec![],
            attributes: vec![],
            content_hash: String::new(),
        }
    }

    #[test]
    fn test_add_symbol() {
        let temp_dir = TempDir::new().unwrap();
        let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

        let symbol = create_test_symbol("test_func", SymbolKind::Function);
        let id = graph.add_symbol(symbol).unwrap();

        assert_eq!(graph.symbol_count(), 1);
        assert!(graph.find_symbol_by_name("test_func").is_some());
        assert_eq!(graph.get_symbol(id).unwrap().name, "test_func");
    }

    #[test]
    fn test_add_dependency() {
        let temp_dir = TempDir::new().unwrap();
        let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

        let func1 = create_test_symbol("func1", SymbolKind::Function);
        let func2 = create_test_symbol("func2", SymbolKind::Function);

        let id1 = graph.add_symbol(func1).unwrap();
        let id2 = graph.add_symbol(func2).unwrap();

        let edge = DependencyEdge {
            kind: EdgeKind::Calls,
            context: None,
            weight: 1,
        };

        graph.add_dependency(id1, id2, edge).unwrap();

        assert_eq!(graph.edge_count(), 1);
        let deps = graph.find_dependencies(id1).unwrap();
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0], id2);
    }
}
