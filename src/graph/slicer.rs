//! Dependency slicing algorithm for extracting context from the symbol graph

use super::symbol_graph::SymbolGraph;
use super::types::{SymbolId, SymbolNode, DependencyEdge, EdgeKind};
use crate::error::Result;
use petgraph::Direction;
use std::collections::{HashSet, VecDeque};
use tracing::debug;

/// Configuration for dependency slicing
#[derive(Debug, Clone)]
pub struct SliceConfig {
    /// Maximum depth for transitive dependencies
    pub max_depth: usize,

    /// Include dependents (reverse dependencies)
    pub include_dependents: bool,

    /// Include dependencies (forward dependencies)
    pub include_dependencies: bool,

    /// Filter by edge kinds
    pub edge_filter: Option<HashSet<EdgeKind>>,

    /// Only include strong dependencies
    pub strong_only: bool,
}

impl Default for SliceConfig {
    fn default() -> Self {
        Self {
            max_depth: 3,
            include_dependents: false,
            include_dependencies: true,
            edge_filter: None,
            strong_only: false,
        }
    }
}

/// Result of a dependency slice
#[derive(Debug, Clone)]
pub struct SliceResult {
    /// Root symbol that was sliced
    pub root: SymbolId,

    /// All symbols in the slice
    pub symbols: Vec<SymbolId>,

    /// Edges within the slice
    pub edges: Vec<(SymbolId, SymbolId, EdgeKind)>,

    /// Depth of each symbol from root
    pub depths: Vec<(SymbolId, usize)>,
}

/// Dependency slicer for extracting contextual slices
pub struct DependencySlicer<'a> {
    graph: &'a SymbolGraph,
    config: SliceConfig,
}

impl<'a> DependencySlicer<'a> {
    pub fn new(graph: &'a SymbolGraph) -> Self {
        Self {
            graph,
            config: SliceConfig::default(),
        }
    }

    pub fn with_config(graph: &'a SymbolGraph, config: SliceConfig) -> Self {
        Self { graph, config }
    }

    /// Get a dependency slice starting from a symbol
    ///
    /// This performs a breadth-first traversal to collect all dependencies
    /// up to the configured maximum depth. O(V + E) complexity where V is
    /// the number of symbols in the slice and E is the number of edges.
    pub fn get_slice(&self, root: SymbolId) -> Result<SliceResult> {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        let mut symbols = Vec::new();
        let mut edges = Vec::new();
        let mut depths = Vec::new();

        // Initialize with root
        queue.push_back((root, 0));
        visited.insert(root);

        while let Some((current, depth)) = queue.pop_front() {
            symbols.push(current);
            depths.push((current, depth));

            if depth >= self.config.max_depth {
                continue;
            }

            // Process dependencies (outgoing edges)
            if self.config.include_dependencies {
                self.process_neighbors(
                    current,
                    depth,
                    Direction::Outgoing,
                    &mut visited,
                    &mut queue,
                    &mut edges,
                );
            }

            // Process dependents (incoming edges)
            if self.config.include_dependents {
                self.process_neighbors(
                    current,
                    depth,
                    Direction::Incoming,
                    &mut visited,
                    &mut queue,
                    &mut edges,
                );
            }
        }

        debug!(
            "Sliced {} symbols and {} edges from root {:?}",
            symbols.len(),
            edges.len(),
            root
        );

        Ok(SliceResult {
            root,
            symbols,
            edges,
            depths,
        })
    }

    /// Get a minimal slice containing only direct dependencies
    pub fn get_direct_slice(&self, root: SymbolId) -> Result<SliceResult> {
        let mut config = self.config.clone();
        config.max_depth = 1;
        config.include_dependents = false;

        let slicer = Self::with_config(self.graph, config);
        slicer.get_slice(root)
    }

    /// Get a full transitive closure of dependencies
    pub fn get_transitive_closure(&self, root: SymbolId) -> Result<SliceResult> {
        let mut config = self.config.clone();
        config.max_depth = usize::MAX;

        let slicer = Self::with_config(self.graph, config);
        slicer.get_slice(root)
    }

    /// Get symbols that both depend on and are depended by the root
    pub fn get_bidirectional_slice(&self, root: SymbolId) -> Result<SliceResult> {
        let mut config = self.config.clone();
        config.include_dependents = true;
        config.include_dependencies = true;

        let slicer = Self::with_config(self.graph, config);
        slicer.get_slice(root)
    }

    fn process_neighbors(
        &self,
        current: SymbolId,
        depth: usize,
        direction: Direction,
        visited: &mut HashSet<SymbolId>,
        queue: &mut VecDeque<(SymbolId, usize)>,
        edges: &mut Vec<(SymbolId, SymbolId, EdgeKind)>,
    ) {
        let graph_ref = self.graph.graph();

        for edge in graph_ref.edges_directed(current, direction) {
            let neighbor = match direction {
                Direction::Outgoing => edge.target(),
                Direction::Incoming => edge.source(),
            };

            let edge_weight = edge.weight();

            // Apply edge filter
            if let Some(ref filter) = self.config.edge_filter {
                if !filter.contains(&edge_weight.kind) {
                    continue;
                }
            }

            // Apply strong-only filter
            if self.config.strong_only && !edge_weight.kind.is_strong() {
                continue;
            }

            // Record edge
            let (from, to) = match direction {
                Direction::Outgoing => (current, neighbor),
                Direction::Incoming => (neighbor, current),
            };
            edges.push((from, to, edge_weight.kind));

            // Add to queue if not visited
            if visited.insert(neighbor) {
                queue.push_back((neighbor, depth + 1));
            }
        }
    }

    /// Generate a textual representation of the slice
    pub fn format_slice(&self, slice: &SliceResult) -> Result<String> {
        let mut output = String::new();

        output.push_str(&format!("Dependency Slice (root: {:?})\n", slice.root));
        output.push_str(&format!("Symbols: {}\n", slice.symbols.len()));
        output.push_str(&format!("Edges: {}\n\n", slice.edges.len()));

        // Group by depth
        let mut by_depth: Vec<Vec<SymbolId>> = vec![Vec::new(); self.config.max_depth + 1];
        for (symbol_id, depth) in &slice.depths {
            if *depth < by_depth.len() {
                by_depth[*depth].push(*symbol_id);
            }
        }

        for (depth, symbols) in by_depth.iter().enumerate() {
            if symbols.is_empty() {
                continue;
            }

            output.push_str(&format!("Depth {}:\n", depth));
            for &symbol_id in symbols {
                if let Ok(symbol) = self.graph.get_symbol(symbol_id) {
                    output.push_str(&format!(
                        "  - {} ({:?}) at {}:{}\n",
                        symbol.name,
                        symbol.kind,
                        symbol.location.file.display(),
                        symbol.location.line
                    ));
                }
            }
            output.push('\n');
        }

        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::types::*;
    use std::path::PathBuf;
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
    fn test_direct_slice() {
        let temp_dir = TempDir::new().unwrap();
        let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

        // Create a simple dependency chain: A -> B -> C
        let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
        let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();
        let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Function)).unwrap();

        graph.add_dependency(a, b, DependencyEdge {
            kind: EdgeKind::Calls,
            context: None,
            weight: 1,
        }).unwrap();

        graph.add_dependency(b, c, DependencyEdge {
            kind: EdgeKind::Calls,
            context: None,
            weight: 1,
        }).unwrap();

        let slicer = DependencySlicer::new(&graph);
        let slice = slicer.get_direct_slice(a).unwrap();

        // Should only include A and B (depth 1)
        assert_eq!(slice.symbols.len(), 2);
        assert!(slice.symbols.contains(&a));
        assert!(slice.symbols.contains(&b));
        assert!(!slice.symbols.contains(&c));
    }

    #[test]
    fn test_transitive_dependencies() {
        let temp_dir = TempDir::new().unwrap();
        let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

        // Create: A -> B -> C
        let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
        let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();
        let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Function)).unwrap();

        graph.add_dependency(a, b, DependencyEdge {
            kind: EdgeKind::Calls,
            context: None,
            weight: 1,
        }).unwrap();

        graph.add_dependency(b, c, DependencyEdge {
            kind: EdgeKind::Calls,
            context: None,
            weight: 1,
        }).unwrap();

        let config = SliceConfig {
            max_depth: 2,
            include_dependencies: true,
            include_dependents: false,
            edge_filter: None,
            strong_only: false,
        };

        let slicer = DependencySlicer::with_config(&graph, config);
        let slice = slicer.get_slice(a).unwrap();

        // Should include all three symbols
        assert_eq!(slice.symbols.len(), 3);
        assert!(slice.symbols.contains(&a));
        assert!(slice.symbols.contains(&b));
        assert!(slice.symbols.contains(&c));
    }
}
