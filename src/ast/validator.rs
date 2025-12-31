//! AST Validator Module
//!
//! Provides fast syntax validation without requiring full compilation.
//! Validates Rust code structure using AST-only checks.

use syn::{parse_file, Error};
use std::fmt;

/// Validation error with location information
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub severity: ErrorSeverity,
}

/// Error severity levels
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorSeverity {
    Error,
    Warning,
    Info,
}

/// Validation result
#[derive(Debug)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationError>,
    pub warnings: Vec<ValidationError>,
}

impl ValidationResult {
    /// Create a successful validation result
    pub fn success() -> Self {
        Self {
            valid: true,
            errors: Vec::new(),
            warnings: Vec::new(),
        }
    }

    /// Create a failed validation result with errors
    pub fn failure(errors: Vec<ValidationError>) -> Self {
        Self {
            valid: false,
            errors,
            warnings: Vec::new(),
        }
    }

    /// Add a warning to the result
    pub fn with_warning(mut self, warning: ValidationError) -> Self {
        self.warnings.push(warning);
        self
    }

    /// Check if there are any errors
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    /// Get total count of issues (errors + warnings)
    pub fn total_issues(&self) -> usize {
        self.errors.len() + self.warnings.len()
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} at line {}, column {}: {}",
            self.severity, self.line, self.column, self.message
        )
    }
}

/// Validate Rust source code syntax without compilation
pub fn validate_syntax(source: &str) -> ValidationResult {
    match parse_file(source) {
        Ok(_) => {
            // Basic syntax is valid
            let mut result = ValidationResult::success();

            // Run additional semantic checks
            result = check_naming_conventions(source, result);
            result = check_code_smells(source, result);

            result
        }
        Err(err) => {
            let errors = vec![syn_error_to_validation_error(&err)];
            ValidationResult::failure(errors)
        }
    }
}

/// Validate a code snippet for basic syntax correctness
pub fn quick_validate(code_snippet: &str) -> bool {
    parse_file(code_snippet).is_ok()
}

/// Convert syn::Error to ValidationError
fn syn_error_to_validation_error(err: &Error) -> ValidationError {
    let span = err.span();
    let line = span.start().line;
    let column = span.start().column;

    ValidationError {
        line,
        column,
        message: err.to_string(),
        severity: ErrorSeverity::Error,
    }
}

/// Check for basic naming convention violations
fn check_naming_conventions(source: &str, mut result: ValidationResult) -> ValidationResult {
    // Check for snake_case function names
    let lines: Vec<&str> = source.lines().collect();

    for (line_num, line) in lines.iter().enumerate() {
        // Simple regex-like check for function definitions
        if line.contains("fn ") {
            if let Some(fn_name_start) = line.find("fn ") {
                let after_fn = &line[fn_name_start + 3..];
                if let Some(paren_pos) = after_fn.find('(') {
                    let fn_name = after_fn[..paren_pos].trim();

                    // Check if name contains uppercase (not snake_case)
                    if fn_name.chars().any(|c| c.is_uppercase()) {
                        result = result.with_warning(ValidationError {
                            line: line_num + 1,
                            column: fn_name_start + 1,
                            message: format!(
                                "Function '{}' should use snake_case naming convention",
                                fn_name
                            ),
                            severity: ErrorSeverity::Warning,
                        });
                    }
                }
            }
        }

        // Check for CamelCase struct/enum names
        if line.contains("struct ") || line.contains("enum ") {
            let keyword = if line.contains("struct ") { "struct " } else { "enum " };
            if let Some(name_start) = line.find(keyword) {
                let after_keyword = &line[name_start + keyword.len()..];
                let name: String = after_keyword
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();

                // Check if first character is lowercase (not CamelCase)
                if let Some(first_char) = name.chars().next() {
                    if first_char.is_lowercase() {
                        result = result.with_warning(ValidationError {
                            line: line_num + 1,
                            column: name_start + 1,
                            message: format!(
                                "{} '{}' should use CamelCase naming convention",
                                keyword.trim(), name
                            ),
                            severity: ErrorSeverity::Warning,
                        });
                    }
                }
            }
        }
    }

    result
}

/// Check for common code smells
fn check_code_smells(source: &str, mut result: ValidationResult) -> ValidationResult {
    let lines: Vec<&str> = source.lines().collect();

    // Check for very long lines (>120 characters)
    for (line_num, line) in lines.iter().enumerate() {
        if line.len() > 120 {
            result = result.with_warning(ValidationError {
                line: line_num + 1,
                column: 121,
                message: format!("Line exceeds 120 characters ({} characters)", line.len()),
                severity: ErrorSeverity::Info,
            });
        }
    }

    // Check for TODO/FIXME comments
    for (line_num, line) in lines.iter().enumerate() {
        if line.contains("TODO") || line.contains("FIXME") {
            result = result.with_warning(ValidationError {
                line: line_num + 1,
                column: 1,
                message: "Code contains TODO/FIXME comment".to_string(),
                severity: ErrorSeverity::Info,
            });
        }
    }

    // Check for unwrap() calls (potential panics)
    for (line_num, line) in lines.iter().enumerate() {
        if line.contains(".unwrap()") {
            result = result.with_warning(ValidationError {
                line: line_num + 1,
                column: line.find(".unwrap()").unwrap_or(0) + 1,
                message: "Use of .unwrap() may cause panic, consider proper error handling".to_string(),
                severity: ErrorSeverity::Warning,
            });
        }
    }

    result
}

/// Validate multiple code snippets in batch
pub fn batch_validate(snippets: &[&str]) -> Vec<ValidationResult> {
    snippets.iter().map(|s| validate_syntax(s)).collect()
}

/// Generate a formatted error report
pub fn format_error_report(result: &ValidationResult) -> String {
    let mut report = String::new();

    if result.valid {
        report.push_str("✓ Validation passed\n");
    } else {
        report.push_str("✗ Validation failed\n");
    }

    if !result.errors.is_empty() {
        report.push_str(&format!("\nErrors ({}):\n", result.errors.len()));
        for error in &result.errors {
            report.push_str(&format!("  {}\n", error));
        }
    }

    if !result.warnings.is_empty() {
        report.push_str(&format!("\nWarnings ({}):\n", result.warnings.len()));
        for warning in &result.warnings {
            report.push_str(&format!("  {}\n", warning));
        }
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_syntax() {
        let code = r#"
            pub fn add(x: i32, y: i32) -> i32 {
                x + y
            }
        "#;

        let result = validate_syntax(code);
        assert!(result.valid);
        assert_eq!(result.errors.len(), 0);
    }

    #[test]
    fn test_invalid_syntax() {
        let code = r#"
            pub fn add(x: i32, y: i32 -> i32 {
                x + y
            }
        "#;

        let result = validate_syntax(code);
        assert!(!result.valid);
        assert!(!result.errors.is_empty());
    }

    #[test]
    fn test_naming_convention_warning() {
        let code = r#"
            pub fn ProcessOrder(id: u64) -> bool {
                true
            }
        "#;

        let result = validate_syntax(code);
        assert!(result.valid); // Syntax is valid
        assert!(!result.warnings.is_empty()); // But has naming warnings
    }

    #[test]
    fn test_unwrap_warning() {
        let code = r#"
            pub fn get_value() -> i32 {
                Some(42).unwrap()
            }
        "#;

        let result = validate_syntax(code);
        assert!(result.valid);
        assert!(result.warnings.iter().any(|w| w.message.contains("unwrap")));
    }

    #[test]
    fn test_quick_validate() {
        assert!(quick_validate("fn test() {}"));
        assert!(!quick_validate("fn test("));
    }

    #[test]
    fn test_batch_validate() {
        let snippets = vec![
            "fn valid() {}",
            "fn invalid(",
            "pub struct Test {}",
        ];

        let results = batch_validate(&snippets);
        assert_eq!(results.len(), 3);
        assert!(results[0].valid);
        assert!(!results[1].valid);
        assert!(results[2].valid);
    }
}
