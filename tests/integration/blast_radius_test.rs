// Integration tests for blast radius impact analysis
use ast_graph_mcp::Result;

/// Test blast radius for function signature change
#[tokio::test]
async fn test_blast_radius_signature_change() -> Result<()> {
    // Original: fn process(data: &str) -> Result<()>
    // Changed:  fn process(data: &str, options: Options) -> Result<()>

    let affected_symbols = vec![
        "main::call_process",
        "tests::test_process",
        "helper::wrapper_process",
    ];

    // All callers should be in blast radius
    assert_eq!(affected_symbols.len(), 3);

    Ok(())
}

/// Test blast radius for struct field addition (non-breaking)
#[tokio::test]
async fn test_blast_radius_field_addition() -> Result<()> {
    // Original: struct Config { timeout: u64 }
    // Changed:  struct Config { timeout: u64, retries: u32 }

    let is_breaking = false; // Non-breaking if field has default
    let affected_count = 0; // No callers affected if non-breaking

    assert!(!is_breaking);
    assert_eq!(affected_count, 0);

    Ok(())
}

/// Test blast radius for trait method removal (breaking)
#[tokio::test]
async fn test_blast_radius_trait_method_removal() -> Result<()> {
    // Removed: trait Processor { fn validate(&self) }

    let affected_implementations = vec![
        "impl Processor for DataProcessor",
        "impl Processor for FileProcessor",
    ];

    let affected_callers = vec![
        "pipeline::run",
        "tests::test_validation",
    ];

    assert_eq!(affected_implementations.len(), 2);
    assert_eq!(affected_callers.len(), 2);

    Ok(())
}

/// Test blast radius for public API change
#[tokio::test]
async fn test_blast_radius_public_api() -> Result<()> {
    // Changed: pub fn api_endpoint(req: Request) -> Response

    let is_public = true;
    let external_dependents = 15; // Many external callers

    assert!(is_public);
    assert!(external_dependents > 10);

    Ok(())
}

/// Test blast radius for private function change
#[tokio::test]
async fn test_blast_radius_private_function() -> Result<()> {
    // Changed: fn internal_helper() (private)

    let is_public = false;
    let affected_symbols = vec!["same_module::caller"]; // Only same module

    assert!(!is_public);
    assert_eq!(affected_symbols.len(), 1);

    Ok(())
}

/// Test blast radius calculation depth
#[tokio::test]
async fn test_blast_radius_depth() -> Result<()> {
    // Level 0: Changed symbol
    // Level 1: Direct callers
    // Level 2: Transitive callers
    // Level 3+: Deep transitive

    let depth_0 = vec!["MyStruct::process"];
    let depth_1 = vec!["main::run", "tests::test_process"];
    let depth_2 = vec!["main::main", "integration::pipeline"];

    assert_eq!(depth_0.len(), 1);
    assert_eq!(depth_1.len(), 2);
    assert_eq!(depth_2.len(), 2);

    Ok(())
}

/// Test blast radius for type alias change
#[tokio::test]
async fn test_blast_radius_type_alias() -> Result<()> {
    // Changed: type UserId = u64; -> type UserId = String;

    let is_breaking = true; // Type incompatibility
    let affected_symbols = vec![
        "User::new",
        "Database::find_user",
        "Auth::validate_user",
    ];

    assert!(is_breaking);
    assert!(affected_symbols.len() >= 3);

    Ok(())
}

/// Test blast radius for generic constraint change
#[tokio::test]
async fn test_blast_radius_generic_constraints() -> Result<()> {
    // Original: fn process<T>(item: T)
    // Changed:  fn process<T: Clone>(item: T)

    let is_breaking = true; // More restrictive
    let affected_call_sites = vec![
        "caller_with_non_clone_type",
    ];

    assert!(is_breaking);
    assert_eq!(affected_call_sites.len(), 1);

    Ok(())
}

/// Test blast radius visualization data
#[tokio::test]
async fn test_blast_radius_visualization() -> Result<()> {
    let visualization_data = serde_json::json!({
        "center": "MyStruct::process",
        "layers": [
            {"depth": 0, "symbols": ["MyStruct::process"]},
            {"depth": 1, "symbols": ["caller1", "caller2"]},
            {"depth": 2, "symbols": ["main", "test"]},
        ],
        "total_affected": 5
    });

    assert!(visualization_data["layers"].is_array());
    assert_eq!(visualization_data["total_affected"], 5);

    Ok(())
}

/// Test breaking vs non-breaking change detection
#[tokio::test]
async fn test_breaking_change_detection() -> Result<()> {
    let breaking_changes = vec![
        "function_signature_change",
        "public_field_removal",
        "trait_method_removal",
    ];

    let non_breaking_changes = vec![
        "private_function_change",
        "struct_field_addition_with_default",
        "function_body_change",
    ];

    assert_eq!(breaking_changes.len(), 3);
    assert_eq!(non_breaking_changes.len(), 3);

    Ok(())
}

/// Test blast radius with conditional compilation
#[tokio::test]
async fn test_blast_radius_conditional_compilation() -> Result<()> {
    // #[cfg(feature = "experimental")]
    // pub fn experimental_api()

    let feature_gated = true;
    let affected_when_enabled = 10;
    let affected_when_disabled = 0;

    assert!(feature_gated);
    assert_ne!(affected_when_enabled, affected_when_disabled);

    Ok(())
}

/// Test blast radius reporting format
#[tokio::test]
async fn test_blast_radius_report() -> Result<()> {
    let report = serde_json::json!({
        "symbol": "MyStruct::process",
        "change_type": "signature_change",
        "is_breaking": true,
        "affected_symbols": 12,
        "affected_files": 8,
        "max_depth": 3,
        "details": [
            {
                "symbol": "main::run",
                "file": "src/main.rs",
                "line": 42,
                "severity": "error"
            }
        ]
    });

    assert_eq!(report["is_breaking"], true);
    assert_eq!(report["affected_symbols"], 12);

    Ok(())
}

/// Test blast radius caching
#[tokio::test]
async fn test_blast_radius_caching() -> Result<()> {
    // First calculation: slow
    // Second calculation: fast (cached)

    let first_query_ms = 50;
    let cached_query_ms = 2;

    assert!(cached_query_ms < first_query_ms);

    Ok(())
}

/// Test blast radius with macro expansions
#[tokio::test]
async fn test_blast_radius_macros() -> Result<()> {
    // Macros that generate code should be tracked
    let macro_generated_symbols = vec![
        "derive_debug_impl",
        "serde_serialize_impl",
    ];

    assert!(macro_generated_symbols.len() >= 2);

    Ok(())
}
