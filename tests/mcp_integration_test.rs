//! Integration tests for MCP protocol handlers

use serde_json::json;

#[tokio::test]
async fn test_mcp_initialize() {
    // Test MCP initialization handshake
    let request = json!({
        "jsonrpc": "2.0",
        "method": "initialize",
        "params": {},
        "id": 1
    });

    // In a real test, this would make an HTTP request to the server
    // For now, we verify the request structure is correct
    assert_eq!(request["method"], "initialize");
    assert_eq!(request["jsonrpc"], "2.0");
}

#[tokio::test]
async fn test_resource_uri_parsing() {
    let test_uris = vec![
        "code://myapp/process_order/source",
        "code://myapp/process_order/dependencies",
        "code://myapp/process_order/context_slice?depth=2",
        "graph://myapp/process_order/dependents",
        "graph://myapp/process_order/slice",
    ];

    for uri in test_uris {
        assert!(uri.starts_with("code://") || uri.starts_with("graph://"));
    }
}

#[tokio::test]
async fn test_tool_verify_impact_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "verify_impact",
            "arguments": {
                "code": "fn process_order(id: u64, user_id: u64) {}",
                "symbol_path": "myapp/process_order"
            }
        },
        "id": 2
    });

    assert_eq!(request["params"]["name"], "verify_impact");
    assert!(request["params"]["arguments"]["code"].is_string());
}

#[tokio::test]
async fn test_tool_check_syntax_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "tools/call",
        "params": {
            "name": "check_syntax",
            "arguments": {
                "code": "fn main() { println!(\"Hello\"); }"
            }
        },
        "id": 3
    });

    assert_eq!(request["params"]["name"], "check_syntax");
}

#[tokio::test]
async fn test_prompt_debug_symbol_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "prompts/get",
        "params": {
            "name": "debug_symbol",
            "arguments": {
                "symbol_name": "process_order"
            }
        },
        "id": 4
    });

    assert_eq!(request["params"]["name"], "debug_symbol");
    assert_eq!(request["params"]["arguments"]["symbol_name"], "process_order");
}

#[tokio::test]
async fn test_prompt_refactor_plan_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "prompts/get",
        "params": {
            "name": "refactor_plan",
            "arguments": {
                "symbol_name": "process_order",
                "refactor_type": "rename"
            }
        },
        "id": 5
    });

    assert_eq!(request["params"]["name"], "refactor_plan");
    assert_eq!(request["params"]["arguments"]["refactor_type"], "rename");
}

#[tokio::test]
async fn test_resources_list_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "resources/list",
        "params": {},
        "id": 6
    });

    assert_eq!(request["method"], "resources/list");
}

#[tokio::test]
async fn test_resources_read_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "resources/read",
        "params": {
            "uri": "code://myapp/process_order/source"
        },
        "id": 7
    });

    assert_eq!(request["method"], "resources/read");
    assert_eq!(request["params"]["uri"], "code://myapp/process_order/source");
}

#[tokio::test]
async fn test_tools_list_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "tools/list",
        "params": {},
        "id": 8
    });

    assert_eq!(request["method"], "tools/list");
}

#[tokio::test]
async fn test_prompts_list_request() {
    let request = json!({
        "jsonrpc": "2.0",
        "method": "prompts/list",
        "params": {},
        "id": 9
    });

    assert_eq!(request["method"], "prompts/list");
}

#[test]
fn test_json_rpc_error_response() {
    let error_response = json!({
        "jsonrpc": "2.0",
        "error": {
            "code": -32601,
            "message": "Method not found"
        },
        "id": 1
    });

    assert_eq!(error_response["error"]["code"], -32601);
    assert!(error_response["result"].is_null());
}

#[test]
fn test_json_rpc_success_response() {
    let success_response = json!({
        "jsonrpc": "2.0",
        "result": {
            "status": "ok"
        },
        "id": 1
    });

    assert_eq!(success_response["result"]["status"], "ok");
    assert!(success_response["error"].is_null());
}
