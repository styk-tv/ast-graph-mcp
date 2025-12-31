// MCP protocol implementation

pub mod types;
pub mod handlers;
pub mod server;
pub mod resources;
pub mod tools;
pub mod prompts;
pub mod cache_tools;
pub mod cache_resources;

pub use types::*;
pub use handlers::*;
pub use server::McpServer;
pub use cache_tools::CacheToolHandler;
pub use cache_resources::CacheResourceHandler;

/// MCP Protocol version
pub const MCP_VERSION: &str = "2024-11-05";

/// Server name
pub const SERVER_NAME: &str = "ast-tensor";

/// Server version
pub const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");
