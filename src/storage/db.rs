use super::{SledStorage, Storage};
use crate::{graph::SymbolGraph, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// High-level database wrapper for AST-Graph-MCP
pub struct Database {
    storage: SledStorage,
}

impl Database {
    /// Create a new database instance
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let storage = SledStorage::new(path)?;
        Ok(Self { storage })
    }

    /// Health check for the database
    pub fn health_check(&self) -> Result<()> {
        // Try a simple operation to verify database is responsive
        let test_key = b"__health_check__";
        self.storage.set(test_key, &true)?;
        self.storage.delete(test_key)?;
        Ok(())
    }

    /// Store a symbol graph
    pub fn store_graph(&self, graph_id: &str, graph: &SymbolGraph) -> Result<()> {
        let key = format!("graph:{}", graph_id);
        self.storage.set(key, graph)?;
        Ok(())
    }

    /// Retrieve a symbol graph
    pub fn get_graph(&self, graph_id: &str) -> Result<Option<SymbolGraph>> {
        let key = format!("graph:{}", graph_id);
        self.storage.get(key)
    }

    /// Delete a symbol graph
    pub fn delete_graph(&self, graph_id: &str) -> Result<()> {
        let key = format!("graph:{}", graph_id);
        self.storage.delete(key)?;
        Ok(())
    }

    /// List all graph IDs
    pub fn list_graphs(&self) -> Result<Vec<String>> {
        let keys = self.storage.list_keys("graph:")?;
        let graph_ids = keys
            .into_iter()
            .filter_map(|key| {
                String::from_utf8(key)
                    .ok()
                    .and_then(|s| s.strip_prefix("graph:").map(|id| id.to_string()))
            })
            .collect();
        Ok(graph_ids)
    }

    /// Store AST metadata
    pub fn store_ast_metadata(&self, ast_id: &str, metadata: &ASTMetadata) -> Result<()> {
        let key = format!("ast:{}", ast_id);
        self.storage.set(key, metadata)?;
        Ok(())
    }

    /// Get AST metadata
    pub fn get_ast_metadata(&self, ast_id: &str) -> Result<Option<ASTMetadata>> {
        let key = format!("ast:{}", ast_id);
        self.storage.get(key)
    }

    /// Store file metadata
    pub fn store_file_metadata(&self, file_path: &str, metadata: &FileMetadata) -> Result<()> {
        let key = format!("file:{}", file_path);
        self.storage.set(key, metadata)?;
        Ok(())
    }

    /// Get file metadata
    pub fn get_file_metadata(&self, file_path: &str) -> Result<Option<FileMetadata>> {
        let key = format!("file:{}", file_path);
        self.storage.get(key)
    }

    /// Flush database to disk
    pub fn flush(&self) -> Result<()> {
        self.storage.flush()
    }

    /// Get database statistics
    pub fn stats(&self) -> Result<DatabaseStats> {
        Ok(DatabaseStats {
            size_on_disk: self.storage.size_on_disk()?,
            graph_count: self.list_graphs()?.len(),
        })
    }
}

/// AST metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ASTMetadata {
    pub ast_id: String,
    pub file_path: Option<String>,
    pub language: String,
    pub node_count: usize,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// File metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileMetadata {
    pub file_path: String,
    pub last_modified: chrono::DateTime<chrono::Utc>,
    pub ast_id: Option<String>,
    pub graph_id: Option<String>,
}

/// Database statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseStats {
    pub size_on_disk: u64,
    pub graph_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{Symbol, SymbolGraph, LegacySymbolKind};

    #[test]
    fn test_database_creation() -> Result<()> {
        let temp_dir = tempfile::tempdir().unwrap();
        let db = Database::new(temp_dir.path())?;
        assert!(db.health_check().is_ok());
        Ok(())
    }

    #[test]
    fn test_store_and_retrieve_graph() -> Result<()> {
        let temp_dir = tempfile::tempdir().unwrap();
        let db = Database::new(temp_dir.path())?;

        let mut graph = SymbolGraph::new();
        graph.add_symbol(Symbol::new("test_fn", LegacySymbolKind::Function));

        db.store_graph("test_graph", &graph)?;

        let retrieved = db.get_graph("test_graph")?;
        assert!(retrieved.is_some());

        Ok(())
    }

    #[test]
    fn test_list_graphs() -> Result<()> {
        let temp_dir = tempfile::tempdir().unwrap();
        let db = Database::new(temp_dir.path())?;

        let graph1 = SymbolGraph::new();
        let graph2 = SymbolGraph::new();

        db.store_graph("graph1", &graph1)?;
        db.store_graph("graph2", &graph2)?;

        let graphs = db.list_graphs()?;
        assert_eq!(graphs.len(), 2);

        Ok(())
    }
}
