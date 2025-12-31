//! MCP Resource Handlers
//!
//! Implements handlers for code:// and graph:// URI schemes.
//! Provides context slicing, dependency retrieval, and source code access.

use anyhow::{anyhow, Context, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::fs;
use tracing::{debug, info};

/// Resource types supported by the MCP server
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceType {
    /// code://{crate}/{module}/{symbol} - Full source code
    CodeSource,
    /// code://{symbol}/dependencies - JSON list of dependencies
    CodeDependencies,
    /// code://{symbol}/context_slice?depth=N - Virtual file with context
    CodeContextSlice,
    /// graph://{symbol}/dependents - List of symbols depending on this
    GraphDependents,
    /// graph://{symbol}/slice - Virtual file: symbol + dep signatures
    GraphSlice,
}

/// Resource URI parameters
#[derive(Debug, Clone)]
pub struct ResourceUri {
    pub scheme: String,
    pub path: String,
    pub params: std::collections::HashMap<String, String>,
}

impl ResourceUri {
    /// Parse a resource URI
    pub fn parse(uri: &str) -> Result<Self> {
        let uri_regex = Regex::new(r"^([a-z]+)://([^?]+)(?:\?(.+))?$")?;

        let caps = uri_regex
            .captures(uri)
            .ok_or_else(|| anyhow!("Invalid URI format: {}", uri))?;

        let scheme = caps.get(1).unwrap().as_str().to_string();
        let path = caps.get(2).unwrap().as_str().to_string();

        let mut params = std::collections::HashMap::new();
        if let Some(query) = caps.get(3) {
            for pair in query.as_str().split('&') {
                if let Some((key, value)) = pair.split_once('=') {
                    params.insert(key.to_string(), value.to_string());
                }
            }
        }

        Ok(Self { scheme, path, params })
    }

    /// Get resource type
    pub fn resource_type(&self) -> Result<ResourceType> {
        match self.scheme.as_str() {
            "code" => {
                if self.path.ends_with("/dependencies") {
                    Ok(ResourceType::CodeDependencies)
                } else if self.path.ends_with("/context_slice") || self.params.contains_key("depth") {
                    Ok(ResourceType::CodeContextSlice)
                } else {
                    Ok(ResourceType::CodeSource)
                }
            }
            "graph" => {
                if self.path.ends_with("/dependents") {
                    Ok(ResourceType::GraphDependents)
                } else if self.path.ends_with("/slice") {
                    Ok(ResourceType::GraphSlice)
                } else {
                    Err(anyhow!("Unknown graph resource type: {}", self.path))
                }
            }
            _ => Err(anyhow!("Unknown URI scheme: {}", self.scheme)),
        }
    }

    /// Get depth parameter for context slicing
    pub fn depth(&self) -> usize {
        self.params
            .get("depth")
            .and_then(|d| d.parse().ok())
            .unwrap_or(1)
    }
}

/// Resource handler
pub struct ResourceHandler {
    workspace_path: PathBuf,
}

impl ResourceHandler {
    /// Create a new resource handler
    pub fn new(workspace_path: String) -> Result<Self> {
        let path = PathBuf::from(workspace_path);
        if !path.exists() {
            return Err(anyhow!("Workspace path does not exist: {:?}", path));
        }

        Ok(Self {
            workspace_path: path,
        })
    }

    /// List available resources
    pub async fn list_resources(&self, _params: &Value) -> Result<Value> {
        info!("Listing available resources");

        // For now, return a static list of available resource types
        // In production, this would scan the workspace and return actual symbols
        Ok(json!({
            "resources": [
                {
                    "uri": "code://{symbol}/source",
                    "name": "Symbol Source Code",
                    "description": "Full source code of a symbol",
                    "mimeType": "text/x-rust"
                },
                {
                    "uri": "code://{symbol}/dependencies",
                    "name": "Symbol Dependencies",
                    "description": "JSON list of dependencies for a symbol",
                    "mimeType": "application/json"
                },
                {
                    "uri": "code://{symbol}/context_slice",
                    "name": "Context Slice",
                    "description": "Virtual file with symbol and dependency signatures",
                    "mimeType": "text/x-rust"
                },
                {
                    "uri": "graph://{symbol}/dependents",
                    "name": "Symbol Dependents",
                    "description": "List of symbols that depend on this symbol",
                    "mimeType": "application/json"
                },
                {
                    "uri": "graph://{symbol}/slice",
                    "name": "Dependency Slice",
                    "description": "Virtual file with symbol and dependent signatures",
                    "mimeType": "text/x-rust"
                }
            ]
        }))
    }

    /// Read a resource by URI
    pub async fn read_resource(&self, params: &Value) -> Result<Value> {
        let uri_str = params
            .get("uri")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'uri' parameter"))?;

        info!(uri = %uri_str, "Reading resource");

        let uri = ResourceUri::parse(uri_str)?;
        let resource_type = uri.resource_type()?;

        match resource_type {
            ResourceType::CodeSource => self.read_code_source(&uri).await,
            ResourceType::CodeDependencies => self.read_code_dependencies(&uri).await,
            ResourceType::CodeContextSlice => self.read_context_slice(&uri).await,
            ResourceType::GraphDependents => self.read_graph_dependents(&uri).await,
            ResourceType::GraphSlice => self.read_graph_slice(&uri).await,
        }
    }

    /// Read source code for a symbol
    async fn read_code_source(&self, uri: &ResourceUri) -> Result<Value> {
        debug!(path = %uri.path, "Reading source code");

        // Parse symbol path (e.g., "myapp/process_order")
        let symbol_path = self.resolve_symbol_path(&uri.path)?;

        // Read the file
        let content = fs::read_to_string(&symbol_path)
            .with_context(|| format!("Failed to read file: {:?}", symbol_path))?;

        Ok(json!({
            "contents": [{
                "uri": format!("code://{}/source", uri.path),
                "mimeType": "text/x-rust",
                "text": content
            }]
        }))
    }

    /// Read dependencies for a symbol
    async fn read_code_dependencies(&self, uri: &ResourceUri) -> Result<Value> {
        debug!(path = %uri.path, "Reading dependencies");

        // In production, this would use the AST graph to find dependencies
        // For now, return mock data
        let dependencies = vec![
            format!("code://{}/validate_cart", uri.path.split('/').next().unwrap_or("unknown")),
            format!("code://{}/apply_discount", uri.path.split('/').next().unwrap_or("unknown")),
        ];

        Ok(json!({
            "contents": [{
                "uri": format!("code://{}/dependencies", uri.path),
                "mimeType": "application/json",
                "text": serde_json::to_string_pretty(&json!({
                    "symbol": uri.path,
                    "dependencies": dependencies
                }))?
            }]
        }))
    }

    /// Generate context slice with dependencies
    async fn read_context_slice(&self, uri: &ResourceUri) -> Result<Value> {
        let depth = uri.depth();
        debug!(path = %uri.path, depth = depth, "Generating context slice");

        // In production, this would traverse the dependency graph
        // and generate a virtual file with the symbol + dependency signatures
        let context = format!(
            "// Context slice for {} (depth={})\n\
             // Generated by AST-Tensor Context Engine\n\
             \n\
             // Target symbol\n\
             fn {}() {{\n\
                 // Implementation here\n\
             }}\n\
             \n\
             // Dependencies (signatures only)\n\
             fn validate_cart() -> bool;\n\
             fn apply_discount(amount: f64) -> f64;\n",
            uri.path, depth, uri.path.split('/').last().unwrap_or("unknown")
        );

        Ok(json!({
            "contents": [{
                "uri": format!("code://{}/context_slice?depth={}", uri.path, depth),
                "mimeType": "text/x-rust",
                "text": context
            }]
        }))
    }

    /// Read symbols that depend on this symbol
    async fn read_graph_dependents(&self, uri: &ResourceUri) -> Result<Value> {
        debug!(path = %uri.path, "Reading dependents");

        // In production, this would query the dependency graph
        let dependents = vec![
            "src/orders/handler.rs:89",
            "src/api/routes.rs:156",
        ];

        Ok(json!({
            "contents": [{
                "uri": format!("graph://{}/dependents", uri.path),
                "mimeType": "application/json",
                "text": serde_json::to_string_pretty(&json!({
                    "symbol": uri.path,
                    "dependents": dependents
                }))?
            }]
        }))
    }

    /// Generate dependency slice
    async fn read_graph_slice(&self, uri: &ResourceUri) -> Result<Value> {
        debug!(path = %uri.path, "Generating graph slice");

        // In production, this would generate a virtual file with
        // the symbol and all dependent signatures
        let slice = format!(
            "// Dependency slice for {}\n\
             // Shows symbol + all dependents\n\
             \n\
             // Target symbol\n\
             fn {}() {{\n\
                 // Implementation here\n\
             }}\n\
             \n\
             // Dependents (call sites)\n\
             // src/orders/handler.rs:89\n\
             // src/api/routes.rs:156\n",
            uri.path, uri.path.split('/').last().unwrap_or("unknown")
        );

        Ok(json!({
            "contents": [{
                "uri": format!("graph://{}/slice", uri.path),
                "mimeType": "text/x-rust",
                "text": slice
            }]
        }))
    }

    /// Resolve symbol path to file path
    fn resolve_symbol_path(&self, symbol_path: &str) -> Result<PathBuf> {
        // Convert symbol path to file path
        // e.g., "myapp/process_order" -> "src/myapp.rs" or "src/myapp/process_order.rs"

        let parts: Vec<&str> = symbol_path.split('/').collect();

        // Try multiple path variations
        let candidates = vec![
            self.workspace_path.join("src").join(format!("{}.rs", parts[0])),
            self.workspace_path.join("src").join(parts[0]).join("mod.rs"),
            self.workspace_path.join("src").join(symbol_path.replace('/', "/")).with_extension("rs"),
        ];

        for candidate in candidates {
            if candidate.exists() {
                return Ok(candidate);
            }
        }

        Err(anyhow!("Could not resolve symbol path: {}", symbol_path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uri_parsing() {
        let uri = ResourceUri::parse("code://myapp/process_order/source").unwrap();
        assert_eq!(uri.scheme, "code");
        assert_eq!(uri.path, "myapp/process_order/source");

        let uri = ResourceUri::parse("code://myapp/process_order?depth=2").unwrap();
        assert_eq!(uri.depth(), 2);
    }

    #[test]
    fn test_resource_type_detection() {
        let uri = ResourceUri::parse("code://myapp/func/dependencies").unwrap();
        assert_eq!(uri.resource_type().unwrap(), ResourceType::CodeDependencies);

        let uri = ResourceUri::parse("graph://myapp/func/dependents").unwrap();
        assert_eq!(uri.resource_type().unwrap(), ResourceType::GraphDependents);
    }
}
