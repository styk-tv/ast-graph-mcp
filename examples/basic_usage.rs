//! Basic usage example for AST-Graph-MCP Symbol Graph

use ast_graph_mcp::graph::*;
use std::path::PathBuf;
use tempfile::TempDir;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    println!("=== AST-Graph-MCP Layer 1 Example ===\n");

    // Create a temporary directory for the database
    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("example.db");

    // Create a new symbol graph
    println!("1. Creating symbol graph...");
    let mut graph = SymbolGraph::new(&db_path)?;

    // Add some symbols
    println!("2. Adding symbols...");

    let main_func = SymbolNode {
        name: "crate::main".to_string(),
        kind: SymbolKind::Function,
        location: SourceLocation {
            file: PathBuf::from("src/main.rs"),
            line: 10,
            column: 0,
            span_end: Some((15, 1)),
        },
        visibility: Visibility::Public,
        generic_params: vec![],
        attributes: vec![],
        content_hash: "abc123".to_string(),
    };

    let helper_func = SymbolNode {
        name: "crate::helper".to_string(),
        kind: SymbolKind::Function,
        location: SourceLocation {
            file: PathBuf::from("src/main.rs"),
            line: 20,
            column: 0,
            span_end: Some((25, 1)),
        },
        visibility: Visibility::Private,
        generic_params: vec![],
        attributes: vec![],
        content_hash: "def456".to_string(),
    };

    let data_struct = SymbolNode {
        name: "crate::Data".to_string(),
        kind: SymbolKind::Struct,
        location: SourceLocation {
            file: PathBuf::from("src/lib.rs"),
            line: 5,
            column: 0,
            span_end: Some((8, 1)),
        },
        visibility: Visibility::Public,
        generic_params: vec!["T".to_string()],
        attributes: vec!["derive(Debug)".to_string()],
        content_hash: "ghi789".to_string(),
    };

    let main_id = graph.add_symbol(main_func)?;
    let helper_id = graph.add_symbol(helper_func)?;
    let data_id = graph.add_symbol(data_struct)?;

    println!("   Added 3 symbols");

    // Add dependencies
    println!("3. Adding dependencies...");

    // main calls helper
    graph.add_dependency(main_id, helper_id, DependencyEdge {
        kind: EdgeKind::Calls,
        context: Some("main.rs:12".to_string()),
        weight: 1,
    })?;

    // main uses Data
    graph.add_dependency(main_id, data_id, DependencyEdge {
        kind: EdgeKind::DependsOn,
        context: Some("type signature".to_string()),
        weight: 2,
    })?;

    // helper uses Data
    graph.add_dependency(helper_id, data_id, DependencyEdge {
        kind: EdgeKind::DependsOn,
        context: None,
        weight: 1,
    })?;

    println!("   Added 3 dependency edges");

    // Query symbols
    println!("\n4. Querying symbols...");

    if let Some(id) = graph.find_symbol_by_name("crate::main") {
        let symbol = graph.get_symbol(id)?;
        println!("   Found: {} ({:?}) at {}:{}",
                 symbol.name, symbol.kind,
                 symbol.location.file.display(), symbol.location.line);
    }

    // Get dependencies
    println!("\n5. Analyzing dependencies...");

    let deps = graph.find_dependencies(main_id)?;
    println!("   main() has {} dependencies:", deps.len());
    for dep_id in deps {
        let symbol = graph.get_symbol(dep_id)?;
        println!("     - {} ({:?})", symbol.name, symbol.kind);
    }

    // Get dependents
    let dependents = graph.find_dependents(data_id)?;
    println!("\n   Data is used by {} symbols:", dependents.len());
    for dep_id in dependents {
        let symbol = graph.get_symbol(dep_id)?;
        println!("     - {} ({:?})", symbol.name, symbol.kind);
    }

    // Create a dependency slice
    println!("\n6. Creating dependency slice...");

    let config = SliceConfig {
        max_depth: 2,
        include_dependencies: true,
        include_dependents: false,
        edge_filter: None,
        strong_only: false,
    };

    let slicer = DependencySlicer::with_config(&graph, config);
    let slice = slicer.get_slice(main_id)?;

    println!("   Slice from main():");
    println!("     Symbols: {}", slice.symbols.len());
    println!("     Edges: {}", slice.edges.len());

    // Format and display slice
    let formatted = slicer.format_slice(&slice)?;
    println!("\n{}", formatted);

    // Save graph to disk
    println!("7. Saving graph to disk...");
    graph.save()?;
    println!("   Saved to: {:?}", db_path);

    // Display statistics
    println!("\n8. Graph Statistics:");
    let stats = graph.stats();
    println!("   Total symbols: {}", stats.total_symbols);
    println!("   Total edges: {}", stats.total_edges);
    println!("   By kind:");
    for (kind, count) in &stats.symbols_by_kind {
        println!("     {:?}: {}", kind, count);
    }

    // Demonstrate loading
    println!("\n9. Loading graph from disk...");
    let loaded_graph = SymbolGraph::load(&db_path)?;
    println!("   Loaded {} symbols and {} edges",
             loaded_graph.symbol_count(),
             loaded_graph.edge_count());

    println!("\n=== Example Complete ===");

    Ok(())
}
