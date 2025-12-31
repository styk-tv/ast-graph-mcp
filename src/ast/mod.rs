// AST parsing module

use crate::error::{Error, Result};
use syn::{File, Item};

/// AST Parser for Rust code
pub struct ASTParser;

impl ASTParser {
    pub fn new() -> Self {
        Self
    }

    /// Parse Rust source code into AST
    pub fn parse(&self, source: &str) -> Result<File> {
        syn::parse_file(source).map_err(|e| Error::ParseError(e.to_string()))
    }

    /// Extract all symbols from AST
    pub fn extract_symbols(&self, file: &File) -> Vec<String> {
        file.items
            .iter()
            .filter_map(|item| match item {
                Item::Fn(f) => Some(f.sig.ident.to_string()),
                Item::Struct(s) => Some(s.ident.to_string()),
                Item::Enum(e) => Some(e.ident.to_string()),
                Item::Trait(t) => Some(t.ident.to_string()),
                _ => None,
            })
            .collect()
    }
}
