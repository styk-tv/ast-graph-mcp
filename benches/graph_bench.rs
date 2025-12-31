use ast_graph_mcp::graph::*;
use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use std::path::PathBuf;
use tempfile::TempDir;

fn create_test_symbol(name: &str, kind: SymbolKind) -> SymbolNode {
    SymbolNode {
        name: name.to_string(),
        kind,
        location: SourceLocation {
            file: PathBuf::from("bench.rs"),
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

fn bench_symbol_addition(c: &mut Criterion) {
    let mut group = c.benchmark_group("symbol_addition");

    for size in [100, 1000, 10000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                let temp_dir = TempDir::new().unwrap();
                let mut graph = SymbolGraph::new(temp_dir.path().join("bench.db")).unwrap();

                for i in 0..size {
                    let symbol = create_test_symbol(&format!("symbol_{}", i), SymbolKind::Function);
                    graph.add_symbol(symbol).unwrap();
                }
            });
        });
    }
    group.finish();
}

fn bench_symbol_lookup(c: &mut Criterion) {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("bench.db")).unwrap();

    // Populate graph
    for i in 0..10000 {
        let symbol = create_test_symbol(&format!("symbol_{}", i), SymbolKind::Function);
        graph.add_symbol(symbol).unwrap();
    }

    c.bench_function("symbol_lookup_by_name", |b| {
        b.iter(|| {
            black_box(graph.find_symbol_by_name("symbol_5000"));
        });
    });
}

fn bench_dependency_traversal(c: &mut Criterion) {
    let temp_dir = TempDir::new().unwrap();
    let mut graph = SymbolGraph::new(temp_dir.path().join("bench.db")).unwrap();

    // Create a chain of dependencies
    let mut ids = Vec::new();
    for i in 0..1000 {
        let symbol = create_test_symbol(&format!("func_{}", i), SymbolKind::Function);
        ids.push(graph.add_symbol(symbol).unwrap());
    }

    for i in 0..999 {
        graph.add_dependency(ids[i], ids[i + 1], DependencyEdge {
            kind: EdgeKind::Calls,
            context: None,
            weight: 1,
        }).unwrap();
    }

    c.bench_function("dependency_slice", |b| {
        b.iter(|| {
            let slicer = DependencySlicer::new(&graph);
            black_box(slicer.get_slice(ids[0]).unwrap());
        });
    });
}

criterion_group!(benches, bench_symbol_addition, bench_symbol_lookup, bench_dependency_traversal);
criterion_main!(benches);
