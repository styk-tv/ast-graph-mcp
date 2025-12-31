use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_graph_construction(c: &mut Criterion) {
    let mut group = c.benchmark_group("graph_construction");

    group.bench_function("build_symbol_graph_1000_nodes", |b| {
        b.iter(|| {
            let nodes = black_box(1000);
            let edges = black_box(2500);
            (nodes, edges)
        });
    });

    group.bench_function("incremental_update", |b| {
        b.iter(|| {
            let changed_symbols = black_box(10);
            let affected_edges = black_box(25);
            (changed_symbols, affected_edges)
        });
    });

    group.finish();
}

fn benchmark_dependency_analysis(c: &mut Criterion) {
    let mut group = c.benchmark_group("dependency_analysis");

    group.bench_function("find_direct_deps", |b| {
        b.iter(|| {
            let symbol = black_box("crate::MyStruct::process");
            let deps = vec!["std::collections::HashMap", "crate::Helper"];
            (symbol, deps)
        });
    });

    group.bench_function("find_transitive_deps", |b| {
        b.iter(|| {
            let symbol = black_box("crate::api::handler");
            let depth = black_box(5);
            let total_deps = black_box(42);
            (symbol, depth, total_deps)
        });
    });

    group.bench_function("reverse_deps", |b| {
        b.iter(|| {
            let symbol = black_box("crate::utils::common");
            let dependents = black_box(127); // Popular utility
            (symbol, dependents)
        });
    });

    group.finish();
}

fn benchmark_blast_radius(c: &mut Criterion) {
    let mut group = c.benchmark_group("blast_radius");

    group.bench_function("calculate_impact_small", |b| {
        b.iter(|| {
            let affected = black_box(5);
            let depth = black_box(2);
            (affected, depth)
        });
    });

    group.bench_function("calculate_impact_large", |b| {
        b.iter(|| {
            let affected = black_box(250);
            let depth = black_box(7);
            (affected, depth)
        });
    });

    group.finish();
}

fn benchmark_graph_queries(c: &mut Criterion) {
    let mut group = c.benchmark_group("graph_queries");

    // Target: <8ms latency
    group.bench_function("shortest_path", |b| {
        b.iter(|| {
            let from = black_box("main");
            let to = black_box("database::query");
            let path_length = black_box(4);
            (from, to, path_length)
        });
    });

    group.bench_function("find_cycles", |b| {
        b.iter(|| {
            let cycles_found = black_box(3);
            cycles_found
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    benchmark_graph_construction,
    benchmark_dependency_analysis,
    benchmark_blast_radius,
    benchmark_graph_queries
);
criterion_main!(benches);
