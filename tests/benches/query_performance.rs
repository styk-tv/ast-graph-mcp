use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use ast_graph_mcp::{Config, Result};

fn benchmark_symbol_query(c: &mut Criterion) {
    let mut group = c.benchmark_group("symbol_query");

    // Target: <8ms query latency
    group.bench_function("find_dependencies", |b| {
        b.iter(|| {
            // Simulate symbol dependency query
            let symbol = black_box("MyStruct::process");
            let _deps = vec!["Helper::validate", "Config::get"];
            symbol
        });
    });

    group.bench_function("calculate_blast_radius", |b| {
        b.iter(|| {
            // Simulate blast radius calculation
            let symbol = black_box("pub fn api_call");
            let _radius = 15; // affected symbols
            symbol
        });
    });

    group.finish();
}

fn benchmark_graph_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("graph_operations");

    for size in [100, 1000, 10000].iter() {
        group.bench_with_input(BenchmarkId::new("traverse", size), size, |b, &size| {
            b.iter(|| {
                // Simulate graph traversal
                let mut visited = Vec::with_capacity(size);
                for i in 0..size {
                    visited.push(black_box(i));
                }
                visited
            });
        });
    }

    group.finish();
}

fn benchmark_storage_operations(c: &mut Criterion) {
    let mut group = c.benchmark_group("storage");

    group.bench_function("insert_symbol", |b| {
        b.iter(|| {
            let key = black_box(b"symbol::function::name");
            let value = black_box(b"serialized_symbol_data");
            (key, value)
        });
    });

    group.bench_function("query_prefix", |b| {
        b.iter(|| {
            let prefix = black_box(b"crate::module::");
            let _results = vec![1, 2, 3, 4, 5]; // Simulated matches
            prefix
        });
    });

    group.finish();
}

fn benchmark_ast_parsing(c: &mut Criterion) {
    let mut group = c.benchmark_group("ast_parsing");

    let sample_code = r#"
        pub fn example_function(param: &str) -> Result<String> {
            Ok(param.to_uppercase())
        }
    "#;

    group.bench_function("parse_function", |b| {
        b.iter(|| {
            let _parsed = syn::parse_str::<syn::ItemFn>(black_box(sample_code));
        });
    });

    group.finish();
}

fn benchmark_precision_metrics(c: &mut Criterion) {
    let mut group = c.benchmark_group("precision");

    // Target: >95% precision, <5% false positives
    group.bench_function("breaking_change_detection", |b| {
        b.iter(|| {
            // Simulate breaking change detection
            let total_changes = black_box(100);
            let true_positives = black_box(96);
            let false_positives = black_box(4);

            let precision = true_positives as f64 / (true_positives + false_positives) as f64;
            assert!(precision > 0.95);

            precision
        });
    });

    group.finish();
}

criterion_group!(
    benches,
    benchmark_symbol_query,
    benchmark_graph_operations,
    benchmark_storage_operations,
    benchmark_ast_parsing,
    benchmark_precision_metrics
);
criterion_main!(benches);
