//! Source code indexer that builds the symbol graph from Rust files

use super::symbol_graph::SymbolGraph;
use super::types::*;
use crate::error::{Error, Result};
use std::path::{Path, PathBuf};
use syn::{visit::Visit, File, Item, ItemFn, ItemStruct, ItemEnum, ItemTrait, ItemImpl,
          ItemMod, ItemConst, ItemStatic, ItemType, ItemMacro};
use walkdir::WalkDir;
use std::fs;
use std::collections::HashMap;
use tracing::{debug, info, warn};

/// Indexer for building symbol graphs from source code
pub struct Indexer {
    graph: SymbolGraph,
    current_module_path: Vec<String>,
    file_hashes: HashMap<PathBuf, String>,
}

impl Indexer {
    pub fn new(graph: SymbolGraph) -> Self {
        Self {
            graph,
            current_module_path: vec!["crate".to_string()],
            file_hashes: HashMap::new(),
        }
    }

    /// Index a single Rust file
    pub fn index_file(&mut self, file_path: &Path) -> Result<usize> {
        info!("Indexing file: {:?}", file_path);

        // Read file content
        let content = fs::read_to_string(file_path)
            .map_err(|e| Error::Io(e))?;

        // Calculate content hash
        let hash = blake3::hash(content.as_bytes()).to_string();

        // Check if file has changed
        if let Some(existing_hash) = self.file_hashes.get(file_path) {
            if existing_hash == &hash {
                debug!("File unchanged, skipping: {:?}", file_path);
                return Ok(0);
            }

            // File changed, clear old symbols
            self.graph.clear_file(file_path)?;
        }

        // Parse the file
        let syntax_tree = syn::parse_file(&content)
            .map_err(|e| Error::Parse {
                file: file_path.to_path_buf(),
                message: e.to_string(),
            })?;

        // Extract symbols
        let mut visitor = SymbolVisitor {
            graph: &mut self.graph,
            file_path: file_path.to_path_buf(),
            module_path: self.current_module_path.clone(),
            symbols_added: 0,
        };

        visitor.visit_file(&syntax_tree);

        // Update hash
        self.file_hashes.insert(file_path.to_path_buf(), hash);

        info!("Indexed {} symbols from {:?}", visitor.symbols_added, file_path);
        Ok(visitor.symbols_added)
    }

    /// Index an entire directory recursively
    pub fn index_directory(&mut self, dir_path: &Path) -> Result<usize> {
        info!("Indexing directory: {:?}", dir_path);

        let mut total_symbols = 0;

        for entry in WalkDir::new(dir_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Only process .rs files
            if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                match self.index_file(path) {
                    Ok(count) => total_symbols += count,
                    Err(e) => {
                        warn!("Failed to index {:?}: {}", path, e);
                    }
                }
            }
        }

        info!("Indexed {} total symbols from directory", total_symbols);
        Ok(total_symbols)
    }

    /// Get the completed graph
    pub fn into_graph(self) -> SymbolGraph {
        self.graph
    }

    /// Get a reference to the graph
    pub fn graph(&self) -> &SymbolGraph {
        &self.graph
    }

    /// Get a mutable reference to the graph
    pub fn graph_mut(&mut self) -> &mut SymbolGraph {
        &mut self.graph
    }
}

/// AST visitor for extracting symbols
struct SymbolVisitor<'a> {
    graph: &'a mut SymbolGraph,
    file_path: PathBuf,
    module_path: Vec<String>,
    symbols_added: usize,
}

impl<'a> SymbolVisitor<'a> {
    fn qualified_name(&self, name: &str) -> String {
        let mut path = self.module_path.clone();
        path.push(name.to_string());
        path.join("::")
    }

    fn create_location(&self, span: proc_macro2::Span) -> SourceLocation {
        let start = span.start();
        SourceLocation {
            file: self.file_path.clone(),
            line: start.line,
            column: start.column,
            span_end: Some((span.end().line, span.end().column)),
        }
    }

    fn parse_visibility(&self, vis: &syn::Visibility) -> Visibility {
        match vis {
            syn::Visibility::Public(_) => Visibility::Public,
            syn::Visibility::Restricted(r) => {
                // Simplified: just mark as crate or super
                if r.path.segments.first().map(|s| s.ident.to_string()) == Some("crate".to_string()) {
                    Visibility::PubCrate
                } else {
                    Visibility::PubSuper
                }
            }
            syn::Visibility::Inherited => Visibility::Private,
        }
    }

    fn extract_attributes(&self, attrs: &[syn::Attribute]) -> Vec<String> {
        attrs.iter()
            .filter_map(|attr| {
                attr.path().get_ident().map(|i| i.to_string())
            })
            .collect()
    }
}

impl<'a> Visit<'a> for SymbolVisitor<'a> {
    fn visit_item_fn(&mut self, node: &'a ItemFn) {
        let name = node.sig.ident.to_string();
        let qualified_name = self.qualified_name(&name);

        let symbol = SymbolNode {
            name: qualified_name,
            kind: SymbolKind::Function,
            location: self.create_location(node.sig.ident.span()),
            visibility: self.parse_visibility(&node.vis),
            generic_params: node.sig.generics.params.iter()
                .filter_map(|p| {
                    if let syn::GenericParam::Type(t) = p {
                        Some(t.ident.to_string())
                    } else {
                        None
                    }
                })
                .collect(),
            attributes: self.extract_attributes(&node.attrs),
            content_hash: String::new(), // Will be set during indexing
        };

        if let Ok(_) = self.graph.add_symbol(symbol) {
            self.symbols_added += 1;
        }

        syn::visit::visit_item_fn(self, node);
    }

    fn visit_item_struct(&mut self, node: &'a ItemStruct) {
        let name = node.ident.to_string();
        let qualified_name = self.qualified_name(&name);

        let symbol = SymbolNode {
            name: qualified_name,
            kind: SymbolKind::Struct,
            location: self.create_location(node.ident.span()),
            visibility: self.parse_visibility(&node.vis),
            generic_params: node.generics.params.iter()
                .filter_map(|p| {
                    if let syn::GenericParam::Type(t) = p {
                        Some(t.ident.to_string())
                    } else {
                        None
                    }
                })
                .collect(),
            attributes: self.extract_attributes(&node.attrs),
            content_hash: String::new(),
        };

        if let Ok(_) = self.graph.add_symbol(symbol) {
            self.symbols_added += 1;
        }

        syn::visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'a ItemEnum) {
        let name = node.ident.to_string();
        let qualified_name = self.qualified_name(&name);

        let symbol = SymbolNode {
            name: qualified_name,
            kind: SymbolKind::Enum,
            location: self.create_location(node.ident.span()),
            visibility: self.parse_visibility(&node.vis),
            generic_params: node.generics.params.iter()
                .filter_map(|p| {
                    if let syn::GenericParam::Type(t) = p {
                        Some(t.ident.to_string())
                    } else {
                        None
                    }
                })
                .collect(),
            attributes: self.extract_attributes(&node.attrs),
            content_hash: String::new(),
        };

        if let Ok(_) = self.graph.add_symbol(symbol) {
            self.symbols_added += 1;
        }

        syn::visit::visit_item_enum(self, node);
    }

    fn visit_item_trait(&mut self, node: &'a ItemTrait) {
        let name = node.ident.to_string();
        let qualified_name = self.qualified_name(&name);

        let symbol = SymbolNode {
            name: qualified_name,
            kind: SymbolKind::Trait,
            location: self.create_location(node.ident.span()),
            visibility: self.parse_visibility(&node.vis),
            generic_params: node.generics.params.iter()
                .filter_map(|p| {
                    if let syn::GenericParam::Type(t) = p {
                        Some(t.ident.to_string())
                    } else {
                        None
                    }
                })
                .collect(),
            attributes: self.extract_attributes(&node.attrs),
            content_hash: String::new(),
        };

        if let Ok(_) = self.graph.add_symbol(symbol) {
            self.symbols_added += 1;
        }

        syn::visit::visit_item_trait(self, node);
    }

    fn visit_item_mod(&mut self, node: &'a ItemMod) {
        let name = node.ident.to_string();
        let qualified_name = self.qualified_name(&name);

        let symbol = SymbolNode {
            name: qualified_name.clone(),
            kind: SymbolKind::Module,
            location: self.create_location(node.ident.span()),
            visibility: self.parse_visibility(&node.vis),
            generic_params: vec![],
            attributes: self.extract_attributes(&node.attrs),
            content_hash: String::new(),
        };

        if let Ok(_) = self.graph.add_symbol(symbol) {
            self.symbols_added += 1;
        }

        // Enter module scope
        self.module_path.push(name);
        syn::visit::visit_item_mod(self, node);
        self.module_path.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs::File;
    use std::io::Write;

    #[test]
    fn test_index_simple_file() {
        let temp_dir = TempDir::new().unwrap();
        let file_path = temp_dir.path().join("test.rs");

        let mut file = File::create(&file_path).unwrap();
        writeln!(file, "pub fn foo() {{}}\npub struct Bar;").unwrap();

        let graph = SymbolGraph::new(temp_dir.path().join("graph.db")).unwrap();
        let mut indexer = Indexer::new(graph);

        let count = indexer.index_file(&file_path).unwrap();
        assert_eq!(count, 2); // foo and Bar

        let graph = indexer.into_graph();
        assert!(graph.find_symbol_by_name("crate::foo").is_some());
        assert!(graph.find_symbol_by_name("crate::Bar").is_some());
    }
}
