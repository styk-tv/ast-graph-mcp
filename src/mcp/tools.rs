//! MCP Tool Handlers
//!
//! Implements tools for signature verification, blast radius analysis,
//! symbol search, and syntax checking.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use syn::{parse_file, visit::Visit, Item, ItemFn};
use tracing::{debug, info, warn};
use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use walkdir::WalkDir;

/// Tool execution result
#[derive(Debug, Serialize)]
pub struct ToolResult {
    pub success: bool,
    pub data: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl ToolResult {
    pub fn success(data: Value) -> Self {
        Self {
            success: true,
            data,
            error: None,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: Value::Null,
            error: Some(message),
        }
    }
}

/// Tool handler
pub struct ToolHandler {
    workspace_path: PathBuf,
}

impl ToolHandler {
    /// Create a new tool handler
    pub fn new(workspace_path: String) -> Result<Self> {
        let path = PathBuf::from(workspace_path);
        if !path.exists() {
            return Err(anyhow!("Workspace path does not exist: {:?}", path));
        }

        Ok(Self {
            workspace_path: path,
        })
    }

    /// List available tools
    pub async fn list_tools(&self) -> Result<Value> {
        info!("Listing available tools");

        Ok(json!({
            "tools": [
                {
                    "name": "verify_impact",
                    "description": "Analyze the impact of code changes on dependent symbols",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "code": {
                                "type": "string",
                                "description": "The new code snippet to analyze"
                            },
                            "symbol_path": {
                                "type": "string",
                                "description": "Path to the symbol being modified (e.g., 'myapp/process_order')"
                            }
                        },
                        "required": ["code", "symbol_path"]
                    }
                },
                {
                    "name": "analyze_blast_radius",
                    "description": "Find all symbols that depend on a given symbol",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "symbol_path": {
                                "type": "string",
                                "description": "Path to the symbol to analyze"
                            },
                            "include_transitive": {
                                "type": "boolean",
                                "description": "Include transitive dependencies",
                                "default": false
                            }
                        },
                        "required": ["symbol_path"]
                    }
                },
                {
                    "name": "find_symbol",
                    "description": "Fuzzy search for symbols by name",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "query": {
                                "type": "string",
                                "description": "Search query (supports fuzzy matching)"
                            },
                            "limit": {
                                "type": "number",
                                "description": "Maximum number of results",
                                "default": 10
                            }
                        },
                        "required": ["query"]
                    }
                },
                {
                    "name": "check_syntax",
                    "description": "Validate Rust syntax without compilation",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "code": {
                                "type": "string",
                                "description": "Code to validate"
                            }
                        },
                        "required": ["code"]
                    }
                }
            ]
        }))
    }

    /// Call a tool
    pub async fn call_tool(&self, params: &Value) -> Result<Value> {
        let tool_name = params
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'name' parameter"))?;

        let arguments = params
            .get("arguments")
            .ok_or_else(|| anyhow!("Missing 'arguments' parameter"))?;

        info!(tool = %tool_name, "Calling tool");

        let result = match tool_name {
            "verify_impact" => self.verify_impact(arguments).await,
            "analyze_blast_radius" => self.analyze_blast_radius(arguments).await,
            "find_symbol" => self.find_symbol(arguments).await,
            "check_syntax" => self.check_syntax(arguments).await,
            _ => {
                return Err(anyhow!("Unknown tool: {}", tool_name));
            }
        };

        match result {
            Ok(data) => Ok(json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string_pretty(&data)?
                }]
            })),
            Err(e) => Ok(json!({
                "content": [{
                    "type": "text",
                    "text": format!("Error: {}", e)
                }],
                "isError": true
            })),
        }
    }

    /// Verify impact of code changes
    async fn verify_impact(&self, args: &Value) -> Result<Value> {
        let code = args
            .get("code")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'code' argument"))?;

        let symbol_path = args
            .get("symbol_path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'symbol_path' argument"))?;

        debug!(symbol = %symbol_path, "Verifying impact");

        // Parse the new code
        let new_ast = parse_file(code)
            .map_err(|e| anyhow!("Failed to parse code: {}", e))?;

        // Extract function signatures from new code
        let mut visitor = SignatureVisitor::default();
        visitor.visit_file(&new_ast);

        // In production, compare with existing signatures in the graph
        // For now, return mock analysis
        let signature_changed = !visitor.signatures.is_empty();

        let affected_callers = if signature_changed {
            vec![
                "src/orders/handler.rs:89".to_string(),
                "src/api/routes.rs:156".to_string(),
                "tests/integration_test.rs:42".to_string(),
            ]
        } else {
            vec![]
        };

        let status = if affected_callers.is_empty() {
            "safe"
        } else {
            "critical"
        };

        let recommendation = if affected_callers.is_empty() {
            "Change is safe to apply".to_string()
        } else {
            format!("Update {} call sites before committing", affected_callers.len())
        };

        Ok(json!({
            "status": status,
            "signatureChange": signature_changed,
            "affectedCallers": affected_callers,
            "recommendation": recommendation,
            "details": {
                "newSignatures": visitor.signatures,
                "symbolPath": symbol_path
            }
        }))
    }

    /// Analyze blast radius
    async fn analyze_blast_radius(&self, args: &Value) -> Result<Value> {
        let symbol_path = args
            .get("symbol_path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'symbol_path' argument"))?;

        let include_transitive = args
            .get("include_transitive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        debug!(symbol = %symbol_path, transitive = include_transitive, "Analyzing blast radius");

        // In production, traverse the dependency graph
        // For now, return mock data
        let direct_dependents = vec![
            "src/orders/handler.rs:89",
            "src/api/routes.rs:156",
        ];

        let transitive_dependents = if include_transitive {
            vec![
                "src/main.rs:23",
                "src/server/routes.rs:45",
            ]
        } else {
            vec![]
        };

        Ok(json!({
            "symbolPath": symbol_path,
            "directDependents": direct_dependents,
            "transitiveDependents": transitive_dependents,
            "totalAffected": direct_dependents.len() + transitive_dependents.len(),
            "riskLevel": if direct_dependents.len() > 5 { "high" } else { "medium" }
        }))
    }

    /// Find symbols by fuzzy search
    async fn find_symbol(&self, args: &Value) -> Result<Value> {
        let query = args
            .get("query")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'query' argument"))?;

        let limit = args
            .get("limit")
            .and_then(|v| v.as_u64())
            .unwrap_or(10) as usize;

        debug!(query = %query, limit = limit, "Searching symbols");

        // Scan workspace for Rust files
        let mut symbols = Vec::new();
        let matcher = SkimMatcherV2::default();

        for entry in WalkDir::new(&self.workspace_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e: Result<walkdir::DirEntry, _>| e.ok())
            .filter(|e: &walkdir::DirEntry| e.path().extension().map_or(false, |ext| ext == "rs"))
        {
            if let Ok(content) = std::fs::read_to_string(entry.path()) {
                if let Ok(ast) = parse_file(&content) {
                    let mut visitor = SymbolVisitor::default();
                    visitor.visit_file(&ast);

                    for symbol_name in visitor.symbols {
                        if let Some(score) = matcher.fuzzy_match(&symbol_name, query) {
                            symbols.push((symbol_name.clone(), score, entry.path().display().to_string()));
                        }
                    }
                }
            }
        }

        // Sort by score and take top results
        symbols.sort_by(|a, b| b.1.cmp(&a.1));
        symbols.truncate(limit);

        let results: Vec<_> = symbols
            .into_iter()
            .map(|(name, score, path)| {
                json!({
                    "name": name,
                    "uri": format!("code://{}", name),
                    "location": path,
                    "score": score
                })
            })
            .collect();

        Ok(json!({
            "query": query,
            "results": results,
            "total": results.len()
        }))
    }

    /// Check syntax validity
    async fn check_syntax(&self, args: &Value) -> Result<Value> {
        let code = args
            .get("code")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'code' argument"))?;

        debug!("Checking syntax");

        match parse_file(code) {
            Ok(_) => Ok(json!({
                "valid": true,
                "errors": []
            })),
            Err(e) => {
                let error_msg = e.to_string();
                warn!(error = %error_msg, "Syntax error detected");

                Ok(json!({
                    "valid": false,
                    "errors": [{
                        "message": error_msg,
                        "type": "syntax_error"
                    }]
                }))
            }
        }
    }
}

/// AST visitor to extract function signatures
#[derive(Default)]
struct SignatureVisitor {
    signatures: Vec<String>,
}

impl<'ast> Visit<'ast> for SignatureVisitor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let sig = &node.sig;
        let sig_str = quote::quote!(#sig).to_string();
        self.signatures.push(sig_str);
    }
}

/// AST visitor to extract symbol names
#[derive(Default)]
struct SymbolVisitor {
    symbols: Vec<String>,
}

impl<'ast> Visit<'ast> for SymbolVisitor {
    fn visit_item(&mut self, node: &'ast Item) {
        match node {
            Item::Fn(f) => self.symbols.push(f.sig.ident.to_string()),
            Item::Struct(s) => self.symbols.push(s.ident.to_string()),
            Item::Enum(e) => self.symbols.push(e.ident.to_string()),
            Item::Trait(t) => self.symbols.push(t.ident.to_string()),
            Item::Impl(i) => {
                if let Some((_, path, _)) = &i.trait_ {
                    if let Some(segment) = path.segments.last() {
                        self.symbols.push(segment.ident.to_string());
                    }
                }
            }
            _ => {}
        }
        syn::visit::visit_item(self, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_check_syntax_valid() {
        let code = "fn main() { println!(\"Hello\"); }";
        let args = json!({ "code": code });

        let handler = ToolHandler::new(".".to_string()).unwrap();
        let result = handler.check_syntax(&args).await.unwrap();

        assert_eq!(result["valid"], true);
    }

    #[tokio::test]
    async fn test_check_syntax_invalid() {
        let code = "fn main() { this is invalid rust }";
        let args = json!({ "code": code });

        let handler = ToolHandler::new(".".to_string()).unwrap();
        let result = handler.check_syntax(&args).await.unwrap();

        assert_eq!(result["valid"], false);
    }
}
