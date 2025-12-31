// MCP request handlers

use crate::error::Result;
use crate::storage::Database;
use super::types::{JsonRpcRequest, JsonRpcResponse};
use serde_json::json;
use std::sync::Arc;

/// MCP request handlers
pub struct MCPHandlers {
    db: Arc<Database>,
}

impl MCPHandlers {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    /// Handle incoming MCP request
    pub async fn handle_request(&self, request: JsonRpcRequest) -> Result<JsonRpcResponse> {
        match request.method.as_str() {
            "initialize" => self.handle_initialize(request).await,
            "tools/list" => self.handle_tools_list(request).await,
            "tools/call" => self.handle_tools_call(request).await,
            _ => Ok(JsonRpcResponse::error(
                request.id,
                -32601,
                format!("Method not found: {}", request.method),
            )),
        }
    }

    async fn handle_initialize(&self, request: JsonRpcRequest) -> Result<JsonRpcResponse> {
        let result = json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {},
                "resources": {}
            },
            "serverInfo": {
                "name": "ast-graph-mcp",
                "version": env!("CARGO_PKG_VERSION")
            }
        });

        Ok(JsonRpcResponse::success(request.id, result))
    }

    async fn handle_tools_list(&self, request: JsonRpcRequest) -> Result<JsonRpcResponse> {
        let tools = json!({
            "tools": [
                {
                    "name": "analyze_symbol",
                    "description": "Analyze symbol dependencies",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "symbol_path": {"type": "string"}
                        },
                        "required": ["symbol_path"]
                    }
                },
                {
                    "name": "calculate_blast_radius",
                    "description": "Calculate impact of changes",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "symbol": {"type": "string"},
                            "change_type": {"type": "string"}
                        },
                        "required": ["symbol"]
                    }
                }
            ]
        });

        Ok(JsonRpcResponse::success(request.id, tools))
    }

    async fn handle_tools_call(&self, request: JsonRpcRequest) -> Result<JsonRpcResponse> {
        // Stub implementation
        let result = json!({
            "content": [{
                "type": "text",
                "text": "Tool executed successfully"
            }]
        });

        Ok(JsonRpcResponse::success(request.id, result))
    }
}
