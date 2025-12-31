//! MCP Server Implementation
//!
//! Handles JSON-RPC request routing, state management, and response formatting.

use anyhow::Result;
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info};

use super::{
    prompts::PromptHandler,
    resources::ResourceHandler,
    tools::ToolHandler,
    MCP_VERSION, SERVER_NAME, SERVER_VERSION,
};

/// MCP Server State
#[derive(Clone)]
pub struct McpState {
    /// Resource handler for code:// and graph:// URIs
    pub resource_handler: Arc<ResourceHandler>,
    /// Tool handler for MCP tools
    pub tool_handler: Arc<ToolHandler>,
    /// Prompt handler for templates
    pub prompt_handler: Arc<PromptHandler>,
    /// Request counter for monitoring
    pub request_count: Arc<RwLock<u64>>,
}

impl McpState {
    /// Create a new MCP state
    pub fn new(workspace_path: String) -> Result<Self> {
        Ok(Self {
            resource_handler: Arc::new(ResourceHandler::new(workspace_path.clone())?),
            tool_handler: Arc::new(ToolHandler::new(workspace_path.clone())?),
            prompt_handler: Arc::new(PromptHandler::new(workspace_path)?),
            request_count: Arc::new(RwLock::new(0)),
        })
    }

    /// Increment request counter
    async fn increment_requests(&self) {
        let mut count = self.request_count.write().await;
        *count += 1;
    }

    /// Get current request count
    pub async fn get_request_count(&self) -> u64 {
        *self.request_count.read().await
    }
}

/// JSON-RPC 2.0 Request
#[derive(Debug, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    #[serde(default)]
    pub params: Value,
    pub id: Option<Value>,
}

/// JSON-RPC 2.0 Response
#[derive(Debug, Serialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
    pub id: Option<Value>,
}

/// JSON-RPC 2.0 Error
#[derive(Debug, Serialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl JsonRpcError {
    /// Parse error (-32700)
    pub fn parse_error(message: String) -> Self {
        Self {
            code: -32700,
            message,
            data: None,
        }
    }

    /// Invalid request (-32600)
    pub fn invalid_request(message: String) -> Self {
        Self {
            code: -32600,
            message,
            data: None,
        }
    }

    /// Method not found (-32601)
    pub fn method_not_found(message: String) -> Self {
        Self {
            code: -32601,
            message,
            data: None,
        }
    }

    /// Invalid params (-32602)
    pub fn invalid_params(message: String) -> Self {
        Self {
            code: -32602,
            message,
            data: None,
        }
    }

    /// Internal error (-32603)
    pub fn internal_error(message: String) -> Self {
        Self {
            code: -32603,
            message,
            data: None,
        }
    }

    /// Custom error (application-defined)
    pub fn custom(code: i32, message: String, data: Option<Value>) -> Self {
        Self { code, message, data }
    }
}

/// MCP Server
pub struct McpServer {
    state: McpState,
}

impl McpServer {
    /// Create a new MCP server
    pub fn new(workspace_path: String) -> Result<Self> {
        let state = McpState::new(workspace_path)?;
        Ok(Self { state })
    }

    /// Get the Axum router
    pub fn router(&self) -> Router {
        Router::new()
            .route("/mcp", post(handle_mcp_request))
            .route("/health", axum::routing::get(health_check))
            .with_state(self.state.clone())
    }

    /// Get server state
    pub fn state(&self) -> &McpState {
        &self.state
    }
}

/// Health check endpoint
async fn health_check() -> impl IntoResponse {
    Json(json!({
        "status": "healthy",
        "server": SERVER_NAME,
        "version": SERVER_VERSION,
        "mcp_version": MCP_VERSION
    }))
}

/// Main MCP request handler
async fn handle_mcp_request(
    State(state): State<McpState>,
    Json(request): Json<JsonRpcRequest>,
) -> Response {
    state.increment_requests().await;

    info!(
        method = %request.method,
        id = ?request.id,
        "Handling MCP request"
    );

    // Validate JSON-RPC version
    if request.jsonrpc != "2.0" {
        return error_response(
            request.id,
            JsonRpcError::invalid_request("jsonrpc must be '2.0'".to_string()),
        );
    }

    // Route request to appropriate handler
    let result = match request.method.as_str() {
        // MCP Protocol Methods
        "initialize" => handle_initialize(&request.params).await,
        "initialized" => handle_initialized().await,

        // Resource Methods
        "resources/list" => handle_resources_list(&state, &request.params).await,
        "resources/read" => handle_resources_read(&state, &request.params).await,

        // Tool Methods
        "tools/list" => handle_tools_list(&state).await,
        "tools/call" => handle_tools_call(&state, &request.params).await,

        // Prompt Methods
        "prompts/list" => handle_prompts_list(&state).await,
        "prompts/get" => handle_prompts_get(&state, &request.params).await,

        // Unknown method
        _ => Err(JsonRpcError::method_not_found(format!(
            "Method '{}' not found",
            request.method
        ))),
    };

    match result {
        Ok(value) => success_response(request.id, value),
        Err(err) => {
            error!(error = ?err, "Request failed");
            error_response(request.id, err)
        }
    }
}

/// Handle initialize request
async fn handle_initialize(_params: &Value) -> Result<Value, JsonRpcError> {
    info!("Initializing MCP server");

    Ok(json!({
        "protocolVersion": MCP_VERSION,
        "serverInfo": {
            "name": SERVER_NAME,
            "version": SERVER_VERSION
        },
        "capabilities": {
            "resources": {
                "subscribe": false,
                "listChanged": false
            },
            "tools": {},
            "prompts": {}
        }
    }))
}

/// Handle initialized notification
async fn handle_initialized() -> Result<Value, JsonRpcError> {
    info!("MCP server initialized");
    Ok(Value::Null)
}

/// Handle resources/list request
async fn handle_resources_list(
    state: &McpState,
    params: &Value,
) -> Result<Value, JsonRpcError> {
    state
        .resource_handler
        .list_resources(params)
        .await
        .map_err(|e| JsonRpcError::internal_error(e.to_string()))
}

/// Handle resources/read request
async fn handle_resources_read(
    state: &McpState,
    params: &Value,
) -> Result<Value, JsonRpcError> {
    state
        .resource_handler
        .read_resource(params)
        .await
        .map_err(|e| JsonRpcError::internal_error(e.to_string()))
}

/// Handle tools/list request
async fn handle_tools_list(state: &McpState) -> Result<Value, JsonRpcError> {
    state
        .tool_handler
        .list_tools()
        .await
        .map_err(|e| JsonRpcError::internal_error(e.to_string()))
}

/// Handle tools/call request
async fn handle_tools_call(state: &McpState, params: &Value) -> Result<Value, JsonRpcError> {
    state
        .tool_handler
        .call_tool(params)
        .await
        .map_err(|e| JsonRpcError::internal_error(e.to_string()))
}

/// Handle prompts/list request
async fn handle_prompts_list(state: &McpState) -> Result<Value, JsonRpcError> {
    state
        .prompt_handler
        .list_prompts()
        .await
        .map_err(|e| JsonRpcError::internal_error(e.to_string()))
}

/// Handle prompts/get request
async fn handle_prompts_get(state: &McpState, params: &Value) -> Result<Value, JsonRpcError> {
    state
        .prompt_handler
        .get_prompt(params)
        .await
        .map_err(|e| JsonRpcError::internal_error(e.to_string()))
}

/// Create a success response
fn success_response(id: Option<Value>, result: Value) -> Response {
    let response = JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        result: Some(result),
        error: None,
        id,
    };
    (StatusCode::OK, Json(response)).into_response()
}

/// Create an error response
fn error_response(id: Option<Value>, error: JsonRpcError) -> Response {
    let response = JsonRpcResponse {
        jsonrpc: "2.0".to_string(),
        result: None,
        error: Some(error),
        id,
    };
    (StatusCode::OK, Json(response)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_initialize_request() {
        let result = handle_initialize(&Value::Null).await;
        assert!(result.is_ok());

        let response = result.unwrap();
        assert_eq!(response["protocolVersion"], MCP_VERSION);
        assert_eq!(response["serverInfo"]["name"], SERVER_NAME);
    }

    #[test]
    fn test_json_rpc_error_codes() {
        let err = JsonRpcError::parse_error("test".to_string());
        assert_eq!(err.code, -32700);

        let err = JsonRpcError::method_not_found("test".to_string());
        assert_eq!(err.code, -32601);
    }
}
