//! Tests for dependency slicing algorithms

use ast_graph_mcp::graph::*;
use std::path::PathBuf;
use tempfile::TempDir;

fn create_test_symbol(name: &str, kind: SymbolKind) -> SymbolNode {
    SymbolNode {
        name: name.to_string(),
        kind,
        location: SourceLocation {
            file: PathBuf::from("test.rs"),
            line: 1,
            column: 0,
            span_end: None,
        },
        visibility: Visibility::Public,
        generic_params: vec![],
        attributes: vec![],
        content_hash: String::new(),
    }
}

#[test]
fn test_direct_dependencies_slice() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    // Create: A -> B, A -> C
    let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
    let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();
    let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Function)).unwrap();

    let edge = DependencyEdge {
        kind: EdgeKind::Calls,
        context: None,
        weight: 1,
    };

    graph.add_dependency(a, b, edge.clone()).unwrap();
    graph.add_dependency(a, c, edge).unwrap();

    let slicer = DependencySlicer::new(&graph);
    let slice = slicer.get_direct_slice(a).unwrap();

    assert_eq!(slice.root, a);
    assert!(slice.symbols.contains(&a));
    assert!(slice.symbols.contains(&b));
    assert!(slice.symbols.contains(&c));
    assert_eq!(slice.symbols.len(), 3);
}

#[test]
fn test_depth_limited_slice() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    // Create chain: A -> B -> C -> D -> E
    let symbols: Vec<_> = (0..5)
        .map(|i| {
            let name = format!("{}", (b'A' + i) as char);
            graph.add_symbol(create_test_symbol(&name, SymbolKind::Function)).unwrap()
        })
        .collect();

    let edge = DependencyEdge {
        kind: EdgeKind::Calls,
        context: None,
        weight: 1,
    };

    for i in 0..4 {
        graph.add_dependency(symbols[i], symbols[i + 1], edge.clone()).unwrap();
    }

    let config = SliceConfig {
        max_depth: 2,
        include_dependencies: true,
        include_dependents: false,
        edge_filter: None,
        strong_only: false,
    };

    let slicer = DependencySlicer::with_config(&graph, config);
    let slice = slicer.get_slice(symbols[0]).unwrap();

    // Should include A, B, C (depth 0, 1, 2) but not D, E
    assert_eq!(slice.symbols.len(), 3);
    assert!(slice.symbols.contains(&symbols[0])); // A
    assert!(slice.symbols.contains(&symbols[1])); // B
    assert!(slice.symbols.contains(&symbols[2])); // C
    assert!(!slice.symbols.contains(&symbols[3])); // D
    assert!(!slice.symbols.contains(&symbols[4])); // E
}

#[test]
fn test_bidirectional_slice() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    // Create: A -> B <- C
    let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
    let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();
    let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Function)).unwrap();

    let edge = DependencyEdge {
        kind: EdgeKind::Calls,
        context: None,
        weight: 1,
    };

    graph.add_dependency(a, b, edge.clone()).unwrap();
    graph.add_dependency(c, b, edge).unwrap();

    let slicer = DependencySlicer::new(&graph);
    let slice = slicer.get_bidirectional_slice(b).unwrap();

    // Should include A, B, and C
    assert!(slice.symbols.contains(&a));
    assert!(slice.symbols.contains(&b));
    assert!(slice.symbols.contains(&c));
    assert_eq!(slice.symbols.len(), 3);
}

#[test]
fn test_edge_kind_filter() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
    let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();
    let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Struct)).unwrap();

    // A calls B
    graph.add_dependency(a, b, DependencyEdge {
        kind: EdgeKind::Calls,
        context: None,
        weight: 1,
    }).unwrap();

    // A uses C
    graph.add_dependency(a, c, DependencyEdge {
        kind: EdgeKind::Uses,
        context: None,
        weight: 1,
    }).unwrap();

    // Filter only Calls edges
    let mut edge_filter = std::collections::HashSet::new();
    edge_filter.insert(EdgeKind::Calls);

    let config = SliceConfig {
        max_depth: 1,
        include_dependencies: true,
        include_dependents: false,
        edge_filter: Some(edge_filter),
        strong_only: false,
    };

    let slicer = DependencySlicer::with_config(&graph, config);
    let slice = slicer.get_slice(a).unwrap();

    // Should only include A and B (not C)
    assert!(slice.symbols.contains(&a));
    assert!(slice.symbols.contains(&b));
    assert!(!slice.symbols.contains(&c));
}

#[test]
fn test_strong_dependencies_only() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
    let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();
    let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Struct)).unwrap();

    // A calls B (strong)
    graph.add_dependency(a, b, DependencyEdge {
        kind: EdgeKind::Calls,
        context: None,
        weight: 1,
    }).unwrap();

    // A uses C (weak)
    graph.add_dependency(a, c, DependencyEdge {
        kind: EdgeKind::Uses,
        context: None,
        weight: 1,
    }).unwrap();

    let config = SliceConfig {
        max_depth: 1,
        include_dependencies: true,
        include_dependents: false,
        edge_filter: None,
        strong_only: true,
    };

    let slicer = DependencySlicer::with_config(&graph, config);
    let slice = slicer.get_slice(a).unwrap();

    // Should only include strong dependency (B)
    assert!(slice.symbols.contains(&b));
    assert!(!slice.symbols.contains(&c));
}

#[test]
fn test_slice_with_cycle() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    // Create cycle: A -> B -> C -> A
    let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
    let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();
    let c = graph.add_symbol(create_test_symbol("C", SymbolKind::Function)).unwrap();

    let edge = DependencyEdge {
        kind: EdgeKind::Calls,
        context: None,
        weight: 1,
    };

    graph.add_dependency(a, b, edge.clone()).unwrap();
    graph.add_dependency(b, c, edge.clone()).unwrap();
    graph.add_dependency(c, a, edge).unwrap();

    let slicer = DependencySlicer::new(&graph);
    let slice = slicer.get_transitive_closure(a).unwrap();

    // Should handle cycle gracefully and include all symbols
    assert_eq!(slice.symbols.len(), 3);
    assert!(slice.symbols.contains(&a));
    assert!(slice.symbols.contains(&b));
    assert!(slice.symbols.contains(&c));
}

#[test]
fn test_format_slice() {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("test.db")).unwrap();

    let a = graph.add_symbol(create_test_symbol("A", SymbolKind::Function)).unwrap();
    let b = graph.add_symbol(create_test_symbol("B", SymbolKind::Function)).unwrap();

    graph.add_dependency(a, b, DependencyEdge {
        kind: EdgeKind::Calls,
        context: None,
        weight: 1,
    }).unwrap();

    let slicer = DependencySlicer::new(&graph);
    let slice = slicer.get_direct_slice(a).unwrap();
    let formatted = slicer.format_slice(&slice).unwrap();

    assert!(formatted.contains("Dependency Slice"));
    assert!(formatted.contains("Symbols: 2"));
    assert!(formatted.contains("A"));
    assert!(formatted.contains("B"));
}
