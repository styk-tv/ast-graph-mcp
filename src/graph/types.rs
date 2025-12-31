//! Type definitions for the symbol graph

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::collections::HashSet;

/// Unique identifier for symbols in the graph
pub type SymbolId = petgraph::graph::NodeIndex<u32>;

/// Symbol node in the dependency graph
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SymbolNode {
    /// Fully qualified name (e.g., "crate::module::MyStruct")
    pub name: String,

    /// Kind of symbol
    pub kind: SymbolKind,

    /// Source location
    pub location: SourceLocation,

    /// Visibility modifier
    pub visibility: Visibility,

    /// Generic parameters if applicable
    pub generic_params: Vec<String>,

    /// Attributes (e.g., #[derive(Debug)])
    pub attributes: Vec<String>,

    /// Hash of the symbol's content for incremental updates
    pub content_hash: String,
}

/// Kind of symbol
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    Module,
    Struct,
    Enum,
    Union,
    Trait,
    Function,
    Method,
    Const,
    Static,
    Type,
    Impl,
    Macro,
}

impl SymbolKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            SymbolKind::Module => "module",
            SymbolKind::Struct => "struct",
            SymbolKind::Enum => "enum",
            SymbolKind::Union => "union",
            SymbolKind::Trait => "trait",
            SymbolKind::Function => "function",
            SymbolKind::Method => "method",
            SymbolKind::Const => "const",
            SymbolKind::Static => "static",
            SymbolKind::Type => "type",
            SymbolKind::Impl => "impl",
            SymbolKind::Macro => "macro",
        }
    }
}

/// Source code location
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SourceLocation {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
    pub span_end: Option<(usize, usize)>, // (line, column)
}

/// Visibility level
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Visibility {
    Public,
    Crate,
    Super,
    Private,
    PubCrate,
    PubSuper,
    PubIn(u32), // Reference to module ID
}

/// Dependency edge between symbols
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DependencyEdge {
    /// Kind of dependency
    pub kind: EdgeKind,

    /// Optional additional context
    pub context: Option<String>,

    /// Weight for prioritization (higher = more important)
    pub weight: u32,
}

/// Kind of dependency relationship
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EdgeKind {
    /// Function/method calls
    Calls,

    /// Type dependency (uses type in signature)
    DependsOn,

    /// Trait implementation
    Implements,

    /// Module/item usage
    Uses,

    /// Generic bound
    Bounds,

    /// Macro invocation
    Invokes,

    /// Parent-child relationship (e.g., module contains function)
    Contains,

    /// Re-export
    Reexports,
}

impl EdgeKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            EdgeKind::Calls => "calls",
            EdgeKind::DependsOn => "depends_on",
            EdgeKind::Implements => "implements",
            EdgeKind::Uses => "uses",
            EdgeKind::Bounds => "bounds",
            EdgeKind::Invokes => "invokes",
            EdgeKind::Contains => "contains",
            EdgeKind::Reexports => "reexports",
        }
    }

    pub fn is_strong(&self) -> bool {
        matches!(self, EdgeKind::DependsOn | EdgeKind::Implements | EdgeKind::Calls)
    }
}

/// Query filter for symbol search
#[derive(Debug, Clone, Default)]
pub struct SymbolFilter {
    pub kinds: Option<HashSet<SymbolKind>>,
    pub visibility: Option<HashSet<Visibility>>,
    pub file_path: Option<PathBuf>,
    pub name_pattern: Option<String>,
}

impl SymbolFilter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_kinds(mut self, kinds: impl IntoIterator<Item = SymbolKind>) -> Self {
        self.kinds = Some(kinds.into_iter().collect());
        self
    }

    pub fn with_visibility(mut self, vis: impl IntoIterator<Item = Visibility>) -> Self {
        self.visibility = Some(vis.into_iter().collect());
        self
    }

    pub fn with_file(mut self, path: PathBuf) -> Self {
        self.file_path = Some(path);
        self
    }

    pub fn with_name_pattern(mut self, pattern: String) -> Self {
        self.name_pattern = Some(pattern);
        self
    }

    pub fn matches(&self, symbol: &SymbolNode) -> bool {
        if let Some(ref kinds) = self.kinds {
            if !kinds.contains(&symbol.kind) {
                return false;
            }
        }

        if let Some(ref vis) = self.visibility {
            if !vis.contains(&symbol.visibility) {
                return false;
            }
        }

        if let Some(ref path) = self.file_path {
            if &symbol.location.file != path {
                return false;
            }
        }

        if let Some(ref pattern) = self.name_pattern {
            if !symbol.name.contains(pattern) {
                return false;
            }
        }

        true
    }
}
