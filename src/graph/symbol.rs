use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Symbol kind enumeration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SymbolKind {
    Function,
    Struct,
    Enum,
    Trait,
    Impl,
    Module,
    Const,
    Static,
    Type,
    Macro,
    Field,
    Variant,
    Parameter,
    Local,
}

impl SymbolKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Trait => "trait",
            Self::Impl => "impl",
            Self::Module => "module",
            Self::Const => "const",
            Self::Static => "static",
            Self::Type => "type",
            Self::Macro => "macro",
            Self::Field => "field",
            Self::Variant => "variant",
            Self::Parameter => "parameter",
            Self::Local => "local",
        }
    }
}

/// Symbol representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Symbol {
    pub id: String,
    pub name: String,
    pub kind: SymbolKind,
    pub file_path: Option<String>,
    pub span: Option<SourceSpan>,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Source code span
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceSpan {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
}

impl Symbol {
    /// Create a new symbol
    pub fn new(name: impl Into<String>, kind: SymbolKind) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            kind,
            file_path: None,
            span: None,
            metadata: HashMap::new(),
        }
    }

    /// Create a symbol with full information
    pub fn with_location(
        name: impl Into<String>,
        kind: SymbolKind,
        file_path: impl Into<String>,
        span: SourceSpan,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            kind,
            file_path: Some(file_path.into()),
            span: Some(span),
            metadata: HashMap::new(),
        }
    }

    /// Add metadata to the symbol
    pub fn with_metadata(mut self, key: impl Into<String>, value: serde_json::Value) -> Self {
        self.metadata.insert(key.into(), value);
        self
    }

    /// Set file path
    pub fn set_file_path(&mut self, path: impl Into<String>) {
        self.file_path = Some(path.into());
    }

    /// Set source span
    pub fn set_span(&mut self, span: SourceSpan) {
        self.span = Some(span);
    }

    /// Get metadata value
    pub fn get_metadata(&self, key: &str) -> Option<&serde_json::Value> {
        self.metadata.get(key)
    }
}

impl SourceSpan {
    pub fn new(start_line: usize, start_col: usize, end_line: usize, end_col: usize) -> Self {
        Self {
            start_line,
            start_col,
            end_line,
            end_col,
        }
    }

    /// Check if this span contains another span
    pub fn contains(&self, other: &SourceSpan) -> bool {
        (self.start_line < other.start_line
            || (self.start_line == other.start_line && self.start_col <= other.start_col))
            && (self.end_line > other.end_line
                || (self.end_line == other.end_line && self.end_col >= other.end_col))
    }

    /// Check if two spans overlap
    pub fn overlaps(&self, other: &SourceSpan) -> bool {
        !(self.end_line < other.start_line
            || (self.end_line == other.start_line && self.end_col < other.start_col)
            || other.end_line < self.start_line
            || (other.end_line == self.start_line && other.end_col < self.start_col))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_symbol_creation() {
        let symbol = Symbol::new("test_function", SymbolKind::Function);
        assert_eq!(symbol.name, "test_function");
        assert_eq!(symbol.kind, SymbolKind::Function);
        assert!(!symbol.id.is_empty());
    }

    #[test]
    fn test_symbol_with_metadata() {
        let symbol = Symbol::new("test", SymbolKind::Function)
            .with_metadata("visibility", serde_json::json!("pub"));

        assert!(symbol.get_metadata("visibility").is_some());
    }

    #[test]
    fn test_source_span_contains() {
        let outer = SourceSpan::new(1, 0, 10, 0);
        let inner = SourceSpan::new(2, 5, 8, 10);

        assert!(outer.contains(&inner));
        assert!(!inner.contains(&outer));
    }

    #[test]
    fn test_source_span_overlaps() {
        let span1 = SourceSpan::new(1, 0, 5, 0);
        let span2 = SourceSpan::new(3, 0, 7, 0);
        let span3 = SourceSpan::new(10, 0, 15, 0);

        assert!(span1.overlaps(&span2));
        assert!(span2.overlaps(&span1));
        assert!(!span1.overlaps(&span3));
    }
}
