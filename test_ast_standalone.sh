#!/bin/bash
# Standalone test for AST module only

cat > /tmp/test_ast.rs << 'RUST'
#[path = "src/ast/parser.rs"]
mod parser;

#[path = "src/ast/comparator.rs"]
mod comparator;

#[path = "src/ast/validator.rs"]
mod validator;

use parser::*;
use comparator::*;
use validator::*;

fn main() {
    println!("=== Testing AST Layer 2 ===\n");

    // Test 1: Parse function
    let code = "pub fn add(x: i32, y: i32) -> i32 { x + y }";
    match parse_rust_file(code) {
        Ok(parsed) => {
            println!("✓ Test 1: Parse function - PASSED");
            println!("  Functions found: {}", parsed.functions.len());
        }
        Err(e) => {
            println!("✗ Test 1: Parse function - FAILED: {}", e);
        }
    }

    // Test 2: Detect breaking change
    let old = "pub fn process(id: u64) -> bool { true }";
    let new = "pub fn process(id: u64, user_id: u64) -> bool { true }";

    match (parse_rust_file(old), parse_rust_file(new)) {
        (Ok(old_parsed), Ok(new_parsed)) => {
            let result = compare_files(&old_parsed, &new_parsed);
            if !result.breaking_changes.is_empty() {
                println!("✓ Test 2: Detect breaking change - PASSED");
                println!("  Breaking changes: {}", result.breaking_changes.len());
            } else {
                println!("✗ Test 2: Detect breaking change - FAILED");
            }
        }
        _ => println!("✗ Test 2: Parse error"),
    }

    // Test 3: Syntax validation
    let valid = "pub fn test() {}";
    let invalid = "pub fn test(";

    let valid_result = validate_syntax(valid);
    let invalid_result = validate_syntax(invalid);

    if valid_result.valid && !invalid_result.valid {
        println!("✓ Test 3: Syntax validation - PASSED");
    } else {
        println!("✗ Test 3: Syntax validation - FAILED");
    }

    println!("\n=== All AST Layer 2 tests completed ===");
}
RUST

rustc --edition 2021 \
  --extern syn=/Users/neoxr/.cargo/registry/src/index.crates.io-*/syn-2.*/Cargo.toml \
  /tmp/test_ast.rs 2>&1 || echo "Compilation requires proper cargo environment"
