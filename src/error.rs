use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("AST parsing error: {0}")]
    ParseError(String),

    #[error("Graph operation error: {0}")]
    GraphError(String),

    #[error("Storage error: {0}")]
    StorageError(String),

    #[error("Sled database error: {0}")]
    SledError(#[from] sled::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    #[error("MCP protocol error: {0}")]
    McpError(String),

    #[error("Symbol not found: {0}")]
    SymbolNotFound(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Invalid configuration: {0}")]
    ConfigError(String),
}

pub type Result<T> = std::result::Result<T, Error>;
