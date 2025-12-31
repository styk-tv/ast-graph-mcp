use ast_graph_mcp::{ast::RustParser, graph::SymbolGraph, storage::Database, ASTParser};

#[test]
fn test_full_integration() {
    // Create temporary database
    let temp_dir = tempfile::tempdir().unwrap();
    let db = Database::new(temp_dir.path()).unwrap();

    // Test database health
    assert!(db.health_check().is_ok());

    // Test AST parsing
    let parser = RustParser::new();
    let source = r#"
        pub fn hello() -> String {
            "Hello, world!".to_string()
        }
    "#;
    let ast = parser.parse(source).unwrap();
    assert!(ast.node_count() > 0);

    // Test symbol graph
    let mut graph = SymbolGraph::new();
    assert_eq!(graph.stats().node_count, 0);

    // Store graph
    db.store_graph("test_graph", &graph).unwrap();

    // Retrieve graph
    let retrieved = db.get_graph("test_graph").unwrap();
    assert!(retrieved.is_some());
}

#[tokio::test]
async fn test_mcp_server_initialization() {
    use ast_graph_mcp::mcp::{
        handlers::MCPHandlers,
        types::{JsonRpcRequest, JsonRpcResponse},
    };

    let temp_dir = tempfile::tempdir().unwrap();
    let db = std::sync::Arc::new(Database::new(temp_dir.path()).unwrap());
    let handlers = MCPHandlers::new(db);

    let request = JsonRpcRequest {
        jsonrpc: "2.0".to_string(),
        id: Some(serde_json::json!(1)),
        method: "initialize".to_string(),
        params: None,
    };

    let response = handlers.handle_request(request).await.unwrap();
    assert!(response.result.is_some());
    assert!(response.error.is_none());
}
