pub mod ast;
pub mod graph;
pub mod mcp;
pub mod storage;
pub mod comparator;
pub mod error;
pub mod cache;

pub use ast::ASTParser;
pub use graph::SymbolGraph;
pub use storage::Database;
pub use error::{Error, Result};
pub use cache::{Layer3Cache, CacheConfig, CacheStats};

/// Library version information
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MCP_PROTOCOL_VERSION: &str = "1.0.3";

/// Configuration for AST-Graph-MCP
#[derive(Debug, Clone)]
pub struct Config {
    pub storage_path: std::path::PathBuf,
    pub max_graph_size: usize,
    pub query_timeout_ms: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            storage_path: std::path::PathBuf::from("./ast_graph.db"),
            max_graph_size: 100_000,
            query_timeout_ms: 8,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version() {
        assert!(!VERSION.is_empty());
        assert_eq!(MCP_PROTOCOL_VERSION, "1.0.3");
    }
}
