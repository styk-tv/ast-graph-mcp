//! AST Comparison Demo
//!
//! Demonstrates the AST Layer 2 comparison engine detecting breaking changes.

use ast_graph_mcp::ast::{
    parse_rust_file, compare_files, analyze_blast_radius, ImpactLevel,
};
use std::collections::HashMap;

fn main() {
    println!("=== AST Comparison Engine Demo ===\n");

    // Sample old code
    let old_code = r#"
        pub fn process_order(id: u64) -> bool {
            println!("Processing order {}", id);
            true
        }

        pub struct Order {
            pub id: u64,
            pub amount: f64,
        }
    "#;

    // Sample new code with breaking changes
    let new_code = r#"
        pub fn process_order(id: u64, user_id: u64) -> Result<bool, String> {
            println!("Processing order {} for user {}", id, user_id);
            Ok(true)
        }

        pub struct Order {
            pub id: u64,
            pub amount: f64,
            pub status: String,
        }
    "#;

    println!("Old Code:\n{}\n", old_code);
    println!("New Code:\n{}\n", new_code);

    // Step 1: Parse both versions
    println!("Step 1: Parsing AST...");
    let old_parsed = parse_rust_file(old_code).expect("Failed to parse old code");
    let new_parsed = parse_rust_file(new_code).expect("Failed to parse new code");
    println!("  ✓ Parsed {} functions, {} structs from old code",
             old_parsed.functions.len(), old_parsed.structs.len());
    println!("  ✓ Parsed {} functions, {} structs from new code\n",
             new_parsed.functions.len(), new_parsed.structs.len());

    // Step 2: Compare signatures
    println!("Step 2: Comparing signatures...");
    let comparison = compare_files(&old_parsed, &new_parsed);
    println!("  Impact Level: {:?}", comparison.impact_level);
    println!("  Total Changes: {}", comparison.changes.len());
    println!("  Breaking Changes: {}\n", comparison.breaking_changes.len());

    // Display breaking changes
    if !comparison.breaking_changes.is_empty() {
        println!("Breaking Changes Detected:");
        for (i, change) in comparison.breaking_changes.iter().enumerate() {
            println!("  {}. {}", i + 1, change);
        }
        println!();
    }

    // Step 3: Analyze blast radius
    println!("Step 3: Analyzing blast radius...");

    // Simulate call graph (in real use, this comes from Layer 1)
    let mut call_graph = HashMap::new();
    call_graph.insert(
        "process_order".to_string(),
        vec![
            "src/api/routes.rs:42".to_string(),
            "src/handlers/order_handler.rs:156".to_string(),
            "tests/integration_tests.rs:89".to_string(),
        ],
    );

    let blast_radius = analyze_blast_radius("process_order", &comparison, &call_graph);

    println!("  Symbol: {}", blast_radius.target_symbol);
    println!("  Impact: {:?}", blast_radius.impact_level);
    println!("  Signature Changed: {}", blast_radius.signature_changed);
    println!("  Affected Callers: {}", blast_radius.affected_callers.len());

    if !blast_radius.affected_callers.is_empty() {
        println!("\n  Affected Locations:");
        for caller in &blast_radius.affected_callers {
            println!("    - {}", caller);
        }
    }

    println!("\n  Recommendation: {}", blast_radius.recommendation);

    // Summary
    println!("\n=== Summary ===");
    match blast_radius.impact_level {
        ImpactLevel::Critical => {
            println!("⚠️  CRITICAL: This change will break {} call sites!",
                     blast_radius.affected_callers.len());
            println!("Action Required: Update all affected locations before merging.");
        }
        ImpactLevel::High => {
            println!("⚠️  HIGH IMPACT: This change affects {} locations.",
                     blast_radius.affected_callers.len());
            println!("Action Required: Review and update affected code.");
        }
        ImpactLevel::Medium => {
            println!("ℹ️  MEDIUM IMPACT: Limited blast radius ({} locations).",
                     blast_radius.affected_callers.len());
            println!("Action: Consider updating affected code.");
        }
        ImpactLevel::Low => {
            println!("✓ LOW IMPACT: Safe to proceed.");
        }
    }
}
