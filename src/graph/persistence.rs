//! Persistence layer for symbol graph using Sled

use crate::error::{Error, Result};
use super::types::{SymbolNode, DependencyEdge, SymbolId};
use petgraph::graph::DiGraph;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use tracing::{debug, info};

const GRAPH_KEY: &[u8] = b"graph";
const INDEX_KEY: &[u8] = b"index";
const METADATA_KEY: &[u8] = b"metadata";

#[derive(Debug, Serialize, Deserialize)]
struct GraphData {
    nodes: Vec<SymbolNode>,
    edges: Vec<(u32, u32, DependencyEdge)>, // (from_idx, to_idx, edge)
}

#[derive(Debug, Serialize, Deserialize)]
struct Metadata {
    version: u32,
    last_updated: u64,
}

pub struct GraphPersistence {
    db: sled::Db,
}

impl GraphPersistence {
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let db = sled::open(path)?;
        info!("Opened persistence database");
        Ok(Self { db })
    }

    pub fn save(
        &self,
        graph: &DiGraph<SymbolNode, DependencyEdge, u32>,
        symbol_index: &HashMap<String, SymbolId>,
    ) -> Result<()> {
        debug!("Serializing graph with {} nodes", graph.node_count());

        // Serialize nodes
        let nodes: Vec<SymbolNode> = graph
            .node_indices()
            .map(|idx| graph[idx].clone())
            .collect();

        // Serialize edges
        let edges: Vec<(u32, u32, DependencyEdge)> = graph
            .edge_references()
            .map(|edge| {
                (
                    edge.source().index() as u32,
                    edge.target().index() as u32,
                    edge.weight().clone(),
                )
            })
            .collect();

        let graph_data = GraphData { nodes, edges };

        // Serialize index
        let index_data: HashMap<String, u32> = symbol_index
            .iter()
            .map(|(name, idx)| (name.clone(), idx.index() as u32))
            .collect();

        // Save to database
        let graph_bytes = bincode::serialize(&graph_data)?;
        let index_bytes = bincode::serialize(&index_data)?;

        self.db.insert(GRAPH_KEY, graph_bytes)?;
        self.db.insert(INDEX_KEY, index_bytes)?;

        // Save metadata
        let metadata = Metadata {
            version: 1,
            last_updated: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        let metadata_bytes = bincode::serialize(&metadata)?;
        self.db.insert(METADATA_KEY, metadata_bytes)?;

        self.db.flush()?;

        info!(
            "Saved graph: {} nodes, {} edges",
            graph.node_count(),
            graph.edge_count()
        );
        Ok(())
    }

    pub fn load(&self) -> Result<(DiGraph<SymbolNode, DependencyEdge, u32>, HashMap<String, SymbolId>)> {
        // Load graph data
        let graph_bytes = self.db.get(GRAPH_KEY)?
            .ok_or_else(|| Error::Database(sled::Error::Unsupported("Graph data not found".into())))?;

        let graph_data: GraphData = bincode::deserialize(&graph_bytes)?;

        // Rebuild graph
        let mut graph = DiGraph::new();

        // Add nodes
        let node_indices: Vec<_> = graph_data.nodes
            .into_iter()
            .map(|node| graph.add_node(node))
            .collect();

        // Add edges
        for (from_idx, to_idx, edge) in graph_data.edges {
            let from = node_indices[from_idx as usize];
            let to = node_indices[to_idx as usize];
            graph.add_edge(from, to, edge);
        }

        // Load index
        let index_bytes = self.db.get(INDEX_KEY)?
            .ok_or_else(|| Error::Database(sled::Error::Unsupported("Index data not found".into())))?;

        let index_data: HashMap<String, u32> = bincode::deserialize(&index_bytes)?;

        let symbol_index: HashMap<String, SymbolId> = index_data
            .into_iter()
            .map(|(name, idx)| (name, node_indices[idx as usize]))
            .collect();

        info!(
            "Loaded graph: {} nodes, {} edges",
            graph.node_count(),
            graph.edge_count()
        );

        Ok((graph, symbol_index))
    }

    pub fn clear(&self) -> Result<()> {
        self.db.clear()?;
        info!("Cleared database");
        Ok(())
    }
}
