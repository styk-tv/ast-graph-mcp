// Unit tests for AST parser using Syn
use syn::{parse_str, Item, ItemFn, ItemStruct};
use ast_graph_mcp::Result;

#[test]
fn test_parse_function() -> Result<()> {
    let code = r#"
        pub fn hello(name: &str) -> String {
            format!("Hello, {}!", name)
        }
    "#;

    let parsed: ItemFn = parse_str(code).expect("Failed to parse function");

    assert_eq!(parsed.sig.ident.to_string(), "hello");
    assert_eq!(parsed.sig.inputs.len(), 1);
    assert!(parsed.vis.to_token_stream().to_string().contains("pub"));

    Ok(())
}

#[test]
fn test_parse_struct() -> Result<()> {
    let code = r#"
        pub struct User {
            pub id: u64,
            pub name: String,
            email: String,
        }
    "#;

    let parsed: ItemStruct = parse_str(code).expect("Failed to parse struct");

    assert_eq!(parsed.ident.to_string(), "User");

    if let syn::Fields::Named(fields) = &parsed.fields {
        assert_eq!(fields.named.len(), 3);
    }

    Ok(())
}

#[test]
fn test_parse_trait() -> Result<()> {
    let code = r#"
        pub trait Processor {
            fn process(&self, data: &[u8]) -> Result<Vec<u8>>;
            fn validate(&self) -> bool {
                true
            }
        }
    "#;

    let parsed: Item = parse_str(code).expect("Failed to parse trait");

    if let Item::Trait(trait_item) = parsed {
        assert_eq!(trait_item.ident.to_string(), "Processor");
        assert_eq!(trait_item.items.len(), 2);
    } else {
        panic!("Expected trait item");
    }

    Ok(())
}

#[test]
fn test_parse_impl_block() -> Result<()> {
    let code = r#"
        impl MyStruct {
            pub fn new() -> Self {
                MyStruct {}
            }

            fn internal_helper(&self) {}
        }
    "#;

    let parsed: Item = parse_str(code).expect("Failed to parse impl block");

    if let Item::Impl(impl_item) = parsed {
        assert_eq!(impl_item.items.len(), 2);
    } else {
        panic!("Expected impl item");
    }

    Ok(())
}

#[test]
fn test_parse_enum() -> Result<()> {
    let code = r#"
        pub enum Status {
            Active,
            Pending { reason: String },
            Completed(u64),
        }
    "#;

    let parsed: Item = parse_str(code).expect("Failed to parse enum");

    if let Item::Enum(enum_item) = parsed {
        assert_eq!(enum_item.ident.to_string(), "Status");
        assert_eq!(enum_item.variants.len(), 3);
    } else {
        panic!("Expected enum item");
    }

    Ok(())
}

#[test]
fn test_extract_function_signature() -> Result<()> {
    let code = r#"
        fn process<T: Clone>(data: T, options: Option<Config>) -> Result<Output, Error>
        where T: Debug
        {
            todo!()
        }
    "#;

    let parsed: ItemFn = parse_str(code).expect("Failed to parse");

    // Extract signature components
    let name = parsed.sig.ident.to_string();
    let generics = &parsed.sig.generics;
    let inputs = &parsed.sig.inputs;

    assert_eq!(name, "process");
    assert_eq!(generics.params.len(), 1);
    assert_eq!(inputs.len(), 2);

    Ok(())
}

#[test]
fn test_visibility_detection() -> Result<()> {
    let test_cases = vec![
        ("pub fn public_fn() {}", true),
        ("pub(crate) fn crate_fn() {}", false), // Not fully public
        ("fn private_fn() {}", false),
        ("pub struct PublicStruct {}", true),
    ];

    for (code, expected_public) in test_cases {
        let parsed: Item = parse_str(code).expect("Failed to parse");

        let is_public = match &parsed {
            Item::Fn(f) => matches!(f.vis, syn::Visibility::Public(_)),
            Item::Struct(s) => matches!(s.vis, syn::Visibility::Public(_)),
            _ => false,
        };

        assert_eq!(is_public, expected_public, "Failed for: {}", code);
    }

    Ok(())
}

#[test]
fn test_attribute_extraction() -> Result<()> {
    let code = r#"
        #[derive(Debug, Clone)]
        #[serde(rename_all = "camelCase")]
        pub struct Config {
            value: String,
        }
    "#;

    let parsed: ItemStruct = parse_str(code).expect("Failed to parse");

    assert_eq!(parsed.attrs.len(), 2);

    Ok(())
}

#[test]
fn test_generic_bounds_extraction() -> Result<()> {
    let code = r#"
        fn complex<'a, T, U>(data: &'a T) -> U
        where
            T: Clone + Debug + 'a,
            U: Default + From<T>,
        {
            todo!()
        }
    "#;

    let parsed: ItemFn = parse_str(code).expect("Failed to parse");

    let generics = &parsed.sig.generics;
    assert!(generics.params.len() >= 2);

    if let Some(where_clause) = &generics.where_clause {
        assert!(where_clause.predicates.len() >= 2);
    }

    Ok(())
}

#[test]
fn test_async_function_detection() -> Result<()> {
    let code = r#"
        pub async fn fetch_data(url: &str) -> Result<String> {
            todo!()
        }
    "#;

    let parsed: ItemFn = parse_str(code).expect("Failed to parse");

    assert!(parsed.sig.asyncness.is_some());

    Ok(())
}

#[test]
fn test_unsafe_detection() -> Result<()> {
    let code = r#"
        pub unsafe fn dangerous_operation() {
            todo!()
        }
    "#;

    let parsed: ItemFn = parse_str(code).expect("Failed to parse");

    assert!(parsed.sig.unsafety.is_some());

    Ok(())
}

#[test]
fn test_const_function_detection() -> Result<()> {
    let code = r#"
        pub const fn calculate() -> u64 {
            42
        }
    "#;

    let parsed: ItemFn = parse_str(code).expect("Failed to parse");

    assert!(parsed.sig.constness.is_some());

    Ok(())
}

#[test]
fn test_macro_parsing() -> Result<()> {
    let code = r#"
        macro_rules! my_macro {
            ($x:expr) => {
                println!("{}", $x)
            };
        }
    "#;

    let parsed: Item = parse_str(code).expect("Failed to parse macro");

    assert!(matches!(parsed, Item::Macro(_)));

    Ok(())
}

#[test]
fn test_use_statement_parsing() -> Result<()> {
    let code = r#"
        use std::collections::{HashMap, HashSet};
    "#;

    let parsed: Item = parse_str(code).expect("Failed to parse use");

    if let Item::Use(use_item) = parsed {
        assert!(use_item.tree.to_token_stream().to_string().contains("HashMap"));
    }

    Ok(())
}
