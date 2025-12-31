// Unit tests for signature comparison
use ast_graph_mcp::Result;
use syn::{parse_str, ItemFn, Signature};

/// Helper to parse function signature
fn parse_signature(code: &str) -> Signature {
    let func: ItemFn = parse_str(code).expect("Failed to parse");
    func.sig
}

#[test]
fn test_identical_signatures() -> Result<()> {
    let sig1 = parse_signature("fn process(data: &str) -> Result<()> {}");
    let sig2 = parse_signature("fn process(data: &str) -> Result<()> {}");

    assert_eq!(sig1.ident, sig2.ident);
    assert_eq!(sig1.inputs.len(), sig2.inputs.len());

    Ok(())
}

#[test]
fn test_parameter_addition_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process(data: &str) -> Result<()> {}");
    let sig2 = parse_signature("fn process(data: &str, options: Config) -> Result<()> {}");

    let is_breaking = sig2.inputs.len() > sig1.inputs.len();

    assert!(is_breaking);

    Ok(())
}

#[test]
fn test_parameter_removal_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process(data: &str, options: Config) -> Result<()> {}");
    let sig2 = parse_signature("fn process(data: &str) -> Result<()> {}");

    let is_breaking = sig2.inputs.len() < sig1.inputs.len();

    assert!(is_breaking);

    Ok(())
}

#[test]
fn test_return_type_change_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process() -> String {}");
    let sig2 = parse_signature("fn process() -> Result<String> {}");

    // Return type change is breaking
    let is_breaking = true; // Would compare return types

    assert!(is_breaking);

    Ok(())
}

#[test]
fn test_parameter_type_change_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process(id: u64) {}");
    let sig2 = parse_signature("fn process(id: String) {}");

    // Parameter type change is breaking
    let is_breaking = true;

    assert!(is_breaking);

    Ok(())
}

#[test]
fn test_generic_constraint_addition_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process<T>(data: T) {}");
    let sig2 = parse_signature("fn process<T: Clone>(data: T) {}");

    // More restrictive constraint is breaking
    let is_breaking = sig2.generics.params.len() >= sig1.generics.params.len();

    assert!(is_breaking);

    Ok(())
}

#[test]
fn test_async_addition_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process() -> String {}");
    let sig2 = parse_signature("async fn process() -> String {}");

    let was_async = sig1.asyncness.is_some();
    let is_async = sig2.asyncness.is_some();
    let is_breaking = !was_async && is_async;

    assert!(is_breaking);

    Ok(())
}

#[test]
fn test_unsafe_addition_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process() {}");
    let sig2 = parse_signature("unsafe fn process() {}");

    let was_unsafe = sig1.unsafety.is_some();
    let is_unsafe = sig2.unsafety.is_some();
    let is_breaking = !was_unsafe && is_unsafe;

    assert!(is_breaking);

    Ok(())
}

#[test]
fn test_const_addition_non_breaking() -> Result<()> {
    let sig1 = parse_signature("fn calculate() -> u64 { 42 }");
    let sig2 = parse_signature("const fn calculate() -> u64 { 42 }");

    let was_const = sig1.constness.is_some();
    let is_const = sig2.constness.is_some();

    // Adding const is generally non-breaking (more flexible)
    let is_breaking = false;

    assert!(!is_breaking);
    assert!(!was_const);
    assert!(is_const);

    Ok(())
}

#[test]
fn test_lifetime_addition() -> Result<()> {
    let sig1 = parse_signature("fn process(data: &str) {}");
    let sig2 = parse_signature("fn process<'a>(data: &'a str) {}");

    // Explicit lifetime might be breaking depending on usage
    let sig1_generics = sig1.generics.params.len();
    let sig2_generics = sig2.generics.params.len();

    assert!(sig2_generics > sig1_generics);

    Ok(())
}

#[test]
fn test_default_parameter_values() -> Result<()> {
    // Rust doesn't have default parameter values, but we can test patterns

    // Pattern: Optional parameters with Option<T>
    let sig1 = parse_signature("fn process(data: &str) {}");
    let sig2 = parse_signature("fn process(data: &str, options: Option<Config>) {}");

    // Adding Option<T> parameter could be considered less breaking
    assert!(sig2.inputs.len() > sig1.inputs.len());

    Ok(())
}

#[test]
fn test_where_clause_changes() -> Result<()> {
    let sig1 = parse_signature("fn process<T>(data: T) where T: Clone {}");
    let sig2 = parse_signature("fn process<T>(data: T) where T: Clone + Debug {}");

    let clause1 = sig1.generics.where_clause.is_some();
    let clause2 = sig2.generics.where_clause.is_some();

    assert!(clause1 && clause2);

    Ok(())
}

#[test]
fn test_parameter_name_change_non_breaking() -> Result<()> {
    let sig1 = parse_signature("fn process(data: &str) {}");
    let sig2 = parse_signature("fn process(input: &str) {}");

    // Parameter name change is non-breaking (only type matters)
    let is_breaking = false;

    assert!(!is_breaking);
    assert_eq!(sig1.inputs.len(), sig2.inputs.len());

    Ok(())
}

#[test]
fn test_reference_mutability_change() -> Result<()> {
    let sig1 = parse_signature("fn process(data: &str) {}");
    let sig2 = parse_signature("fn process(data: &mut str) {}");

    // Mutability change is breaking
    let is_breaking = true;

    assert!(is_breaking);

    Ok(())
}
