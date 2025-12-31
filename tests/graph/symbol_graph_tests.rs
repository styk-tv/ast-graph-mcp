//! Comprehensive tests for symbol graph operations

use ast_graph_mcp::graph::*;
use std::path::PathBuf;
use tempfile::TempDir;

fn create_test_symbol(name: &str, kind: SymbolKind, file: &str) -> SymbolNode {
    SymbolNode {
        name: name.to_string(),
        kind,
        location: SourceLocation {
            file: PathBuf::from(file),
            line: 1,
            column: 0,
            span_end: None,
        },
        visibility: Visibility::Public,
        generic_params: vec![],
        attributes: vec![],
        content_hash: "test_hash".to_string(),
    }
}

#[test]
fn test_symbol_graph_creation() {
    let temp_dir = TempDir::new().unwrap();
    let graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    assert!(graph.is_empty());
    assert_eq!(graph.symbol_count(), 0);
    assert_eq!(graph.edge_count(), 0);
}

#[test]
fn test_add_and_retrieve_symbols() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    let symbol1 = create_test_symbol("test::foo", SymbolKind::Function, "test.rs");
    let symbol2 = create_test_symbol("test::Bar", SymbolKind::Struct, "test.rs");

    let id1 = graph.add_symbol(symbol1.clone()).unwrap();
    let id2 = graph.add_symbol(symbol2.clone()).unwrap();

    assert_eq!(graph.symbol_count(), 2);

    let retrieved1 = graph.get_symbol(id1).unwrap();
    assert_eq!(retrieved1.name, "test::foo");
    assert_eq!(retrieved1.kind, SymbolKind::Function);

    let retrieved2 = graph.get_symbol(id2).unwrap();
    assert_eq!(retrieved2.name, "test::Bar");
    assert_eq!(retrieved2.kind, SymbolKind::Struct);
}

#[test]
fn test_symbol_lookup_by_name() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    let symbol = create_test_symbol("crate::module::func", SymbolKind::Function, "lib.rs");
    let id = graph.add_symbol(symbol).unwrap();

    let found_id = graph.find_symbol_by_name("crate::module::func").unwrap();
    assert_eq!(found_id, id);

    assert!(graph.find_symbol_by_name("nonexistent").is_none());
}

#[test]
fn test_add_dependencies() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    let caller = create_test_symbol("caller", SymbolKind::Function, "test.rs");
    let callee = create_test_symbol("callee", SymbolKind::Function, "test.rs");

    let caller_id = graph.add_symbol(caller).unwrap();
    let callee_id = graph.add_symbol(callee).unwrap();

    let edge = DependencyEdge {
        kind: EdgeKind::Calls,
        context: Some("line 42".to_string()),
        weight: 1,
    };

    graph.add_dependency(caller_id, callee_id, edge).unwrap();

    assert_eq!(graph.edge_count(), 1);

    let deps = graph.find_dependencies(caller_id).unwrap();
    assert_eq!(deps.len(), 1);
    assert_eq!(deps[0], callee_id);

    let dependents = graph.find_dependents(callee_id).unwrap();
    assert_eq!(dependents.len(), 1);
    assert_eq!(dependents[0], caller_id);
}

#[test]
fn test_file_based_queries() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    let sym1 = create_test_symbol("func1", SymbolKind::Function, "file1.rs");
    let sym2 = create_test_symbol("func2", SymbolKind::Function, "file1.rs");
    let sym3 = create_test_symbol("func3", SymbolKind::Function, "file2.rs");

    graph.add_symbol(sym1).unwrap();
    graph.add_symbol(sym2).unwrap();
    graph.add_symbol(sym3).unwrap();

    let file1_symbols = graph.find_symbols_in_file(&PathBuf::from("file1.rs"));
    assert_eq!(file1_symbols.len(), 2);

    let file2_symbols = graph.find_symbols_in_file(&PathBuf::from("file2.rs"));
    assert_eq!(file2_symbols.len(), 1);
}

#[test]
fn test_symbol_filter() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    graph.add_symbol(create_test_symbol("func", SymbolKind::Function, "test.rs")).unwrap();
    graph.add_symbol(create_test_symbol("Struct", SymbolKind::Struct, "test.rs")).unwrap();
    graph.add_symbol(create_test_symbol("MyTrait", SymbolKind::Trait, "test.rs")).unwrap();

    let filter = SymbolFilter::new()
        .with_kinds(vec![SymbolKind::Function, SymbolKind::Struct]);

    let results = graph.query_symbols(&filter);
    assert_eq!(results.len(), 2);
}

#[test]
fn test_persistence() {
    let temp_dir = TempDir::new().unwrap();
    let db_path = temp_dir.path().join("test.db");

    // Create and populate graph
    {
        let mut graph = SymbolGraph::new(&db_path).unwrap();
        let sym1 = create_test_symbol("func1", SymbolKind::Function, "test.rs");
        let sym2 = create_test_symbol("func2", SymbolKind::Function, "test.rs");

        let id1 = graph.add_symbol(sym1).unwrap();
        let id2 = graph.add_symbol(sym2).unwrap();

        graph.add_dependency(id1, id2, DependencyEdge {
            kind: EdgeKind::Calls,
            context: None,
            weight: 1,
        }).unwrap();

        graph.save().unwrap();
    }

    // Load and verify
    {
        let graph = SymbolGraph::load(&db_path).unwrap();
        assert_eq!(graph.symbol_count(), 2);
        assert_eq!(graph.edge_count(), 1);

        let func1_id = graph.find_symbol_by_name("func1").unwrap();
        let deps = graph.find_dependencies(func1_id).unwrap();
        assert_eq!(deps.len(), 1);
    }
}

#[test]
fn test_transitive_dependencies() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    // Create chain: A -> B -> C -> D
    let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function, "test.rs")).unwrap();
    let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function, "test.rs")).unwrap();
    let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Function, "test.rs")).unwrap();
    let d = graph.add_symbol(create_test_symbol("D", SymbolKind::Function, "test.rs")).unwrap();

    let edge = DependencyEdge { kind: EdgeKind::Calls, context: None, weight: 1 };
    graph.add_dependency(a, b, edge.clone()).unwrap();
    graph.add_dependency(b, c, edge.clone()).unwrap();
    graph.add_dependency(c, d, edge).unwrap();

    // Get transitive closure from A
    let slicer = DependencySlicer::new(&graph);
    let slice = slicer.get_transitive_closure(a).unwrap();

    assert!(slice.symbols.contains(&a));
    assert!(slice.symbols.contains(&b));
    assert!(slice.symbols.contains(&c));
    assert!(slice.symbols.contains(&d));
    assert_eq!(slice.symbols.len(), 4);
}

#[test]
fn test_graph_statistics() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    graph.add_symbol(create_test_symbol("f1", SymbolKind::Function, "test.rs")).unwrap();
    graph.add_symbol(create_test_symbol("f2", SymbolKind::Function, "test.rs")).unwrap();
    graph.add_symbol(create_test_symbol("S1", SymbolKind::Struct, "test.rs")).unwrap();

    let stats = graph.stats();
    assert_eq!(stats.total_symbols, 3);
    assert_eq!(stats.symbols_by_kind.get(&SymbolKind::Function), Some(&2));
    assert_eq!(stats.symbols_by_kind.get(&SymbolKind::Struct), Some(&1));
}
