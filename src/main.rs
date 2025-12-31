//! AST-Tensor Context Engine - MCP Server
//!
//! A Model Context Protocol (MCP) server for intelligent code context management
//! through symbolic dependency slicing.

use anyhow::{Context, Result};
use ast_graph_mcp::mcp::McpServer;
use std::env;
use std::net::SocketAddr;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ast_graph_mcp=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting AST-Tensor Context Engine v{}", env!("CARGO_PKG_VERSION"));

    // Parse command-line arguments
    let args: Vec<String> = env::args().collect();
    let workspace_path = get_workspace_path(&args)?;
    let port = get_port(&args)?;

    info!(workspace = %workspace_path, port = port, "Configuration loaded");

    // Create MCP server
    let server = McpServer::new(workspace_path)
        .context("Failed to create MCP server")?;

    // Build router with CORS support
    let app = server
        .router()
        .layer(
            tower_http::cors::CorsLayer::new()
                .allow_origin(tower_http::cors::Any)
                .allow_methods(tower_http::cors::Any)
                .allow_headers(tower_http::cors::Any),
        )
        .layer(
            tower_http::trace::TraceLayer::new_for_http()
                .make_span_with(tower_http::trace::DefaultMakeSpan::new().level(tracing::Level::INFO))
                .on_response(tower_http::trace::DefaultOnResponse::new().level(tracing::Level::INFO)),
        );

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    info!("🚀 MCP Server listening on http://{}", addr);
    info!("📡 Health check: http://{}/health", addr);
    info!("🔌 MCP endpoint: http://{}/mcp", addr);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .context("Failed to bind to address")?;

    axum::serve(listener, app)
        .await
        .context("Server error")?;

    Ok(())
}

/// Get workspace path from arguments or environment
fn get_workspace_path(args: &[String]) -> Result<String> {
    // Check command-line arguments
    if let Some(pos) = args.iter().position(|arg| arg == "--workspace" || arg == "-w") {
        if let Some(path) = args.get(pos + 1) {
            return Ok(path.clone());
        }
    }

    // Check environment variable
    if let Ok(path) = env::var("AST_GRAPH_WORKSPACE") {
        return Ok(path);
    }

    // Default to current directory
    env::current_dir()
        .context("Failed to get current directory")?
        .to_str()
        .map(String::from)
        .ok_or_else(|| anyhow::anyhow!("Invalid workspace path"))
}

/// Get port from arguments or environment
fn get_port(args: &[String]) -> Result<u16> {
    // Check command-line arguments
    if let Some(pos) = args.iter().position(|arg| arg == "--port" || arg == "-p") {
        if let Some(port_str) = args.get(pos + 1) {
            return port_str
                .parse()
                .context("Invalid port number");
        }
    }

    // Check environment variable
    if let Ok(port_str) = env::var("AST_GRAPH_PORT") {
        return port_str
            .parse()
            .context("Invalid port in AST_GRAPH_PORT");
    }

    // Default port
    Ok(3000)
}
