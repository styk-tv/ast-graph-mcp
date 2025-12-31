//! Integration tests for AST Layer 2
//!
//! Tests the complete workflow: parse → compare → analyze

use ast_graph_mcp::ast::{
    parse_rust_file, compare_files, analyze_blast_radius,
    validate_syntax, ImpactLevel,
};
use std::collections::HashMap;

#[test]
fn test_ast_parser_basic() {
    let source = r#"
        pub fn add(x: i32, y: i32) -> i32 {
            x + y
        }
    "#;

    let parsed = parse_rust_file(source).unwrap();
    assert_eq!(parsed.functions.len(), 1);

    let func = parsed.functions.get("add").unwrap();
    assert_eq!(func.name, "add");
    assert_eq!(func.parameters.len(), 2);
    assert_eq!(func.return_type, "i32");
}

#[test]
fn test_detect_breaking_parameter_addition() {
    let old_code = "pub fn process(id: u64) -> bool { true }";
    let new_code = "pub fn process(id: u64, user_id: u64) -> bool { true }";

    let old_parsed = parse_rust_file(old_code).unwrap();
    let new_parsed = parse_rust_file(new_code).unwrap();

    let result = compare_files(&old_parsed, &new_parsed);

    assert!(!result.breaking_changes.is_empty());
    assert!(matches!(result.impact_level, ImpactLevel::High));
}

#[test]
fn test_detect_return_type_change() {
    let old_code = "pub fn get_value() -> i32 { 42 }";
    let new_code = "pub fn get_value() -> Result<i32, String> { Ok(42) }";

    let old_parsed = parse_rust_file(old_code).unwrap();
    let new_parsed = parse_rust_file(new_code).unwrap();

    let result = compare_files(&old_parsed, &new_parsed);

    assert!(!result.breaking_changes.is_empty());
    assert!(result.affected_symbols.contains("get_value"));
}

#[test]
fn test_blast_radius_analysis() {
    let old_code = "pub fn critical_fn(x: i32) -> i32 { x }";
    let new_code = "pub fn critical_fn(x: i32, y: i32) -> i32 { x + y }";

    let old_parsed = parse_rust_file(old_code).unwrap();
    let new_parsed = parse_rust_file(new_code).unwrap();

    let comparison = compare_files(&old_parsed, &new_parsed);

    // Simulate call graph with 3 callers
    let mut call_graph = HashMap::new();
    call_graph.insert(
        "critical_fn".to_string(),
        vec![
            "src/module_a.rs:42".to_string(),
            "src/module_b.rs:156".to_string(),
            "tests/test.rs:89".to_string(),
        ],
    );

    let blast_radius = analyze_blast_radius("critical_fn", &comparison, &call_graph);

    assert_eq!(blast_radius.target_symbol, "critical_fn");
    assert!(blast_radius.signature_changed);
    assert_eq!(blast_radius.affected_callers.len(), 3);
    assert_eq!(blast_radius.impact_level, ImpactLevel::Medium);
    assert!(blast_radius.recommendation.contains("Update 3 call site"));
}

#[test]
fn test_syntax_validation() {
    let valid_code = "pub fn test() -> i32 { 42 }";
    let invalid_code = "pub fn test( -> i32 { 42 }";

    let valid_result = validate_syntax(valid_code);
    let invalid_result = validate_syntax(invalid_code);

    assert!(valid_result.valid);
    assert!(!invalid_result.valid);
    assert!(!invalid_result.errors.is_empty());
}

#[test]
fn test_full_workflow() {
    let old_code = r#"
        pub fn process_order(id: u64) -> bool {
            println!("Processing {}", id);
            true
        }

        pub struct Order {
            pub id: u64,
            pub amount: f64,
        }
    "#;

    let new_code = r#"
        pub fn process_order(id: u64, user_id: u64) -> Result<bool, String> {
            println!("Processing {} for user {}", id, user_id);
            Ok(true)
        }

        pub struct Order {
            pub id: u64,
            pub amount: f64,
            pub status: String,
        }
    "#;

    // Step 1: Validate syntax
    let old_validation = validate_syntax(old_code);
    let new_validation = validate_syntax(new_code);

    assert!(old_validation.valid);
    assert!(new_validation.valid);

    // Step 2: Parse AST
    let old_parsed = parse_rust_file(old_code).unwrap();
    let new_parsed = parse_rust_file(new_code).unwrap();

    assert_eq!(old_parsed.functions.len(), 1);
    assert_eq!(new_parsed.functions.len(), 1);
    assert_eq!(old_parsed.structs.len(), 1);
    assert_eq!(new_parsed.structs.len(), 1);

    // Step 3: Compare and detect changes
    let comparison = compare_files(&old_parsed, &new_parsed);

    assert!(!comparison.changes.is_empty());
    assert!(!comparison.breaking_changes.is_empty());
    assert!(comparison.affected_symbols.contains("process_order"));

    // Step 4: Analyze blast radius
    let mut call_graph = HashMap::new();
    call_graph.insert(
        "process_order".to_string(),
        vec![
            "src/api/routes.rs:42".to_string(),
            "src/handlers/handler.rs:156".to_string(),
        ],
    );

    let blast_radius = analyze_blast_radius("process_order", &comparison, &call_graph);

    assert_eq!(blast_radius.target_symbol, "process_order");
    assert!(blast_radius.signature_changed);
    assert_eq!(blast_radius.affected_callers.len(), 2);
    assert!(matches!(
        blast_radius.impact_level,
        ImpactLevel::Medium | ImpactLevel::High
    ));
}

#[test]
fn test_non_breaking_field_addition() {
    let old_code = "pub struct User { pub name: String }";
    let new_code = "pub struct User { pub name: String, pub email: String }";

    let old_parsed = parse_rust_file(old_code).unwrap();
    let new_parsed = parse_rust_file(new_code).unwrap();

    let comparison = compare_files(&old_parsed, &new_parsed);

    // Field addition is detected but may not be critical
    assert!(!comparison.changes.is_empty());
}

#[test]
fn test_struct_field_removal() {
    let old_code = "pub struct Config { pub host: String, pub port: u16 }";
    let new_code = "pub struct Config { pub host: String }";

    let old_parsed = parse_rust_file(old_code).unwrap();
    let new_parsed = parse_rust_file(new_code).unwrap();

    let comparison = compare_files(&old_parsed, &new_parsed);

    // Field removal is breaking
    assert!(!comparison.breaking_changes.is_empty());
}

#[test]
fn test_enum_variant_removal() {
    let old_code = "pub enum Status { Active, Inactive, Pending }";
    let new_code = "pub enum Status { Active, Inactive }";

    let old_parsed = parse_rust_file(old_code).unwrap();
    let new_parsed = parse_rust_file(new_code).unwrap();

    let comparison = compare_files(&old_parsed, &new_parsed);

    // Variant removal is breaking
    assert!(!comparison.breaking_changes.is_empty());
}
