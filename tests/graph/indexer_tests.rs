//! Tests for the source code indexer

use ast_graph_mcp::graph::*;
use std::fs::{self, File};
use std::io::Write;
use tempfile::TempDir;

#[test]
fn test_index_simple_function() {
    let temp_dir = TempDir::new().unwrap();
    let src_file = temp_dir.path().join("test.rs");

    let mut file = File::create(&src_file).unwrap();
    writeln!(file, "pub fn hello() {{ println!(\"Hello\"); }}").unwrap();

    let graph = SymbolGraph::new(temp_dir.path().join("graph.db")).unwrap();
    let mut indexer = Indexer::new(graph);

    let count = indexer.index_file(&src_file).unwrap();
    assert_eq!(count, 1);

    let graph = indexer.into_graph();
    let symbol_id = graph.find_symbol_by_name("crate::hello").unwrap();
    let symbol = graph.get_symbol(symbol_id).unwrap();

    assert_eq!(symbol.kind, SymbolKind::Function);
    assert_eq!(symbol.visibility, Visibility::Public);
}

#[test]
fn test_index_struct_with_generics() {
    let temp_dir = TempDir::new().unwrap();
    let src_file = temp_dir.path().join("test.rs");

    let mut file = File::create(&src_file).unwrap();
    writeln!(file, "pub struct Container<T> {{ value: T }}").unwrap();

    let graph = SymbolGraph::new(temp_dir.path().join("graph.db")).unwrap();
    let mut indexer = Indexer::new(graph);

    indexer.index_file(&src_file).unwrap();

    let graph = indexer.into_graph();
    let symbol_id = graph.find_symbol_by_name("crate::Container").unwrap();
    let symbol = graph.get_symbol(symbol_id).unwrap();

    assert_eq!(symbol.kind, SymbolKind::Struct);
    assert_eq!(symbol.generic_params, vec!["T"]);
}

#[test]
fn test_index_module_hierarchy() {
    let temp_dir = TempDir::new().unwrap();
    let src_file = temp_dir.path().join("test.rs");

    let mut file = File::create(&src_file).unwrap();
    writeln!(file, r#"
        pub mod outer {{
            pub fn outer_func() {{}}

            pub mod inner {{
                pub fn inner_func() {{}}
            }}
        }}
    "#).unwrap();

    let graph = SymbolGraph::new(temp_dir.path().join("graph.db")).unwrap();
    let mut indexer = Indexer::new(graph);

    indexer.index_file(&src_file).unwrap();

    let graph = indexer.into_graph();

    assert!(graph.find_symbol_by_name("crate::outer").is_some());
    assert!(graph.find_symbol_by_name("crate::outer::outer_func").is_some());
    assert!(graph.find_symbol_by_name("crate::outer::inner").is_some());
    assert!(graph.find_symbol_by_name("crate::outer::inner::inner_func").is_some());
}

#[test]
fn test_index_multiple_items() {
    let temp_dir = TempDir::new().unwrap();
    let src_file = temp_dir.path().join("test.rs");

    let mut file = File::create(&src_file).unwrap();
    writeln!(file, r#"
        pub struct MyStruct;
        pub enum MyEnum {{ A, B }}
        pub trait MyTrait {{ fn foo(&self); }}
        pub fn my_function() {{}}
        pub const MY_CONST: i32 = 42;
    "#).unwrap();

    let graph = SymbolGraph::new(temp_dir.path().join("graph.db")).unwrap();
    let mut indexer = Indexer::new(graph);

    let count = indexer.index_file(&src_file).unwrap();
    assert!(count >= 4); // At least struct, enum, trait, function
}

#[test]
fn test_incremental_indexing() {
    let temp_dir = TempDir::new().unwrap();
    let src_file = temp_dir.path().join("test.rs");

    // Initial content
    {
        let mut file = File::create(&src_file).unwrap();
        writeln!(file, "pub fn original() {{}}").unwrap();
    }

    let graph = SymbolGraph::new(temp_dir.path().join("graph.db")).unwrap();
    let mut indexer = Indexer::new(graph);

    // First index
    let count1 = indexer.index_file(&src_file).unwrap();
    assert_eq!(count1, 1);

    // Re-index same content (should skip)
    let count2 = indexer.index_file(&src_file).unwrap();
    assert_eq!(count2, 0); // No new symbols

    // Modify file
    {
        let mut file = File::create(&src_file).unwrap();
        writeln!(file, "pub fn modified() {{}}").unwrap();
    }

    // Re-index modified content
    let count3 = indexer.index_file(&src_file).unwrap();
    assert_eq!(count3, 1); // One new symbol

    let graph = indexer.into_graph();
    assert!(graph.find_symbol_by_name("crate::modified").is_some());
    assert!(graph.find_symbol_by_name("crate::original").is_none()); // Old symbol removed
}

#[test]
fn test_index_directory() {
    let temp_dir = TempDir::new().unwrap();
    let src_dir = temp_dir.path().join("src");
    fs::create_dir(&src_dir).unwrap();

    // Create multiple files
    let file1 = src_dir.join("mod1.rs");
    let file2 = src_dir.join("mod2.rs");

    {
        let mut f1 = File::create(&file1).unwrap();
        writeln!(f1, "pub fn func1() {{}}").unwrap();

        let mut f2 = File::create(&file2).unwrap();
        writeln!(f2, "pub fn func2() {{}}").unwrap();
    }

    let graph = SymbolGraph::new(temp_dir.path().join("graph.db")).unwrap();
    let mut indexer = Indexer::new(graph);

    let count = indexer.index_directory(&src_dir).unwrap();
    assert_eq!(count, 2);

    let graph = indexer.into_graph();
    assert!(graph.find_symbol_by_name("crate::func1").is_some());
    assert!(graph.find_symbol_by_name("crate::func2").is_some());
}
