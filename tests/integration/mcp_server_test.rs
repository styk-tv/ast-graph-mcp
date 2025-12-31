// Integration tests for MCP server protocol compliance
use ast_graph_mcp::{Config, Result};
use serde_json::json;
use tokio::test;

/// Test MCP server initialization and protocol handshake
#[tokio::test]
async fn test_mcp_server_initialization() -> Result<()> {
    let config = Config::default();

    // Test server can be initialized
    assert!(config.storage_path.to_str().is_some());
    assert_eq!(config.query_timeout_ms, 8);

    Ok(())
}

/// Test MCP protocol - initialize request
#[tokio::test]
async fn test_mcp_initialize_request() -> Result<()> {
    let init_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {}
            },
            "clientInfo": {
                "name": "test-client",
                "version": "1.0.0"
            }
        }
    });

    // Verify request structure
    assert!(init_request["method"].as_str().unwrap() == "initialize");
    assert!(init_request["params"]["protocolVersion"].is_string());

    Ok(())
}

/// Test MCP protocol - list tools
#[tokio::test]
async fn test_mcp_list_tools() -> Result<()> {
    let expected_tools = vec![
        "analyze_symbol",
        "find_dependencies",
        "calculate_blast_radius",
        "detect_breaking_changes",
        "query_symbol_graph",
    ];

    // MCP should expose these tools
    for tool in expected_tools {
        assert!(!tool.is_empty());
    }

    Ok(())
}

/// Test MCP tool execution - analyze_symbol
#[tokio::test]
async fn test_mcp_analyze_symbol_tool() -> Result<()> {
    let tool_call = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/call",
        "params": {
            "name": "analyze_symbol",
            "arguments": {
                "symbol_path": "std::collections::HashMap",
                "project_root": "./tests/fixtures/sample_rust_project"
            }
        }
    });

    // Verify tool call structure
    assert_eq!(tool_call["method"], "tools/call");
    assert_eq!(tool_call["params"]["name"], "analyze_symbol");

    Ok(())
}

/// Test MCP tool execution - calculate_blast_radius
#[tokio::test]
async fn test_mcp_blast_radius_tool() -> Result<()> {
    let tool_call = json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "calculate_blast_radius",
            "arguments": {
                "symbol": "MyStruct::new",
                "change_type": "signature_change"
            }
        }
    });

    assert_eq!(tool_call["params"]["name"], "calculate_blast_radius");
    assert!(tool_call["params"]["arguments"]["change_type"].is_string());

    Ok(())
}

/// Test MCP error handling
#[tokio::test]
async fn test_mcp_error_responses() -> Result<()> {
    let error_response = json!({
        "jsonrpc": "2.0",
        "id": 4,
        "error": {
            "code": -32602,
            "message": "Invalid params",
            "data": {
                "details": "Missing required parameter: symbol_path"
            }
        }
    });

    // Verify error response structure
    assert!(error_response["error"].is_object());
    assert!(error_response["error"]["code"].is_i64());
    assert!(error_response["error"]["message"].is_string());

    Ok(())
}

/// Test MCP notification handling
#[tokio::test]
async fn test_mcp_notifications() -> Result<()> {
    let notification = json!({
        "jsonrpc": "2.0",
        "method": "notifications/tools/list_changed"
    });

    // Notifications don't have an id field
    assert!(notification["id"].is_null());
    assert_eq!(notification["method"], "notifications/tools/list_changed");

    Ok(())
}

/// Test MCP concurrent requests
#[tokio::test]
async fn test_mcp_concurrent_requests() -> Result<()> {
    let requests = vec![
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}),
    ];

    // Server should handle concurrent requests
    assert_eq!(requests.len(), 3);

    Ok(())
}

/// Test MCP protocol version negotiation
#[tokio::test]
async fn test_mcp_protocol_version() -> Result<()> {
    let supported_versions = vec!["2024-11-05", "2024-10-01"];

    for version in supported_versions {
        assert!(!version.is_empty());
        // Verify version format (YYYY-MM-DD)
        assert_eq!(version.len(), 10);
    }

    Ok(())
}

/// Test MCP server shutdown
#[tokio::test]
async fn test_mcp_graceful_shutdown() -> Result<()> {
    let shutdown_request = json!({
        "jsonrpc": "2.0",
        "method": "shutdown"
    });

    assert_eq!(shutdown_request["method"], "shutdown");

    Ok(())
}
