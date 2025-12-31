//! AST Parser Module
//!
//! Parses Rust code using Syn to extract:
//! - Function signatures (name, parameters, return types)
//! - Struct and enum definitions
//! - Type information and generic parameters
//! - Visibility modifiers

use syn::{
    parse_file, File, Item, ItemEnum, ItemFn, ItemStruct, ReturnType, Type, Visibility,
    FnArg, Pat, PatType, GenericParam, Generics,
};
use std::collections::HashMap;

/// Represents a parsed function signature
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionSignature {
    pub name: String,
    pub visibility: VisibilityLevel,
    pub parameters: Vec<Parameter>,
    pub return_type: String,
    pub generics: Vec<String>,
    pub is_async: bool,
    pub is_unsafe: bool,
}

/// Represents a function parameter
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: String,
    pub type_name: String,
    pub is_mutable: bool,
    pub is_self: bool,
}

/// Represents a struct definition
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructDefinition {
    pub name: String,
    pub visibility: VisibilityLevel,
    pub fields: Vec<FieldDefinition>,
    pub generics: Vec<String>,
}

/// Represents a struct field
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDefinition {
    pub name: String,
    pub type_name: String,
    pub visibility: VisibilityLevel,
}

/// Represents an enum definition
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDefinition {
    pub name: String,
    pub visibility: VisibilityLevel,
    pub variants: Vec<VariantDefinition>,
    pub generics: Vec<String>,
}

/// Represents an enum variant
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantDefinition {
    pub name: String,
    pub fields: Vec<String>, // Simple field types for now
}

/// Visibility level abstraction
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VisibilityLevel {
    Public,
    Crate,
    Super,
    Private,
}

/// Represents all symbols extracted from a source file
#[derive(Debug, Default)]
pub struct ParsedFile {
    pub functions: HashMap<String, FunctionSignature>,
    pub structs: HashMap<String, StructDefinition>,
    pub enums: HashMap<String, EnumDefinition>,
}

/// Parse Rust source code and extract all symbols
pub fn parse_rust_file(source: &str) -> Result<ParsedFile, String> {
    let syntax_tree = parse_file(source)
        .map_err(|e| format!("Parse error: {}", e))?;

    let mut parsed = ParsedFile::default();

    for item in syntax_tree.items {
        match item {
            Item::Fn(func) => {
                let sig = extract_function_signature(&func)?;
                parsed.functions.insert(sig.name.clone(), sig);
            }
            Item::Struct(struct_item) => {
                let def = extract_struct_definition(&struct_item)?;
                parsed.structs.insert(def.name.clone(), def);
            }
            Item::Enum(enum_item) => {
                let def = extract_enum_definition(&enum_item)?;
                parsed.enums.insert(def.name.clone(), def);
            }
            _ => {} // Ignore other items for now
        }
    }

    Ok(parsed)
}

/// Extract function signature from AST
fn extract_function_signature(func: &ItemFn) -> Result<FunctionSignature, String> {
    let name = func.sig.ident.to_string();
    let visibility = parse_visibility(&func.vis);

    let parameters = func.sig.inputs.iter()
        .filter_map(|arg| extract_parameter(arg))
        .collect();

    let return_type = match &func.sig.output {
        ReturnType::Default => "()".to_string(),
        ReturnType::Type(_, ty) => type_to_string(ty),
    };

    let generics = extract_generics(&func.sig.generics);
    let is_async = func.sig.asyncness.is_some();
    let is_unsafe = func.sig.unsafety.is_some();

    Ok(FunctionSignature {
        name,
        visibility,
        parameters,
        return_type,
        generics,
        is_async,
        is_unsafe,
    })
}

/// Extract parameter information from function argument
fn extract_parameter(arg: &FnArg) -> Option<Parameter> {
    match arg {
        FnArg::Receiver(recv) => {
            let type_name = if recv.reference.is_some() {
                if recv.mutability.is_some() {
                    "&mut self".to_string()
                } else {
                    "&self".to_string()
                }
            } else {
                "self".to_string()
            };

            Some(Parameter {
                name: "self".to_string(),
                type_name,
                is_mutable: recv.mutability.is_some(),
                is_self: true,
            })
        }
        FnArg::Typed(PatType { pat, ty, .. }) => {
            let name = if let Pat::Ident(pat_ident) = &**pat {
                pat_ident.ident.to_string()
            } else {
                "_".to_string()
            };

            let type_name = type_to_string(ty);
            let is_mutable = if let Pat::Ident(pat_ident) = &**pat {
                pat_ident.mutability.is_some()
            } else {
                false
            };

            Some(Parameter {
                name,
                type_name,
                is_mutable,
                is_self: false,
            })
        }
    }
}

/// Extract struct definition from AST
fn extract_struct_definition(struct_item: &ItemStruct) -> Result<StructDefinition, String> {
    let name = struct_item.ident.to_string();
    let visibility = parse_visibility(&struct_item.vis);
    let generics = extract_generics(&struct_item.generics);

    let fields = struct_item.fields.iter()
        .filter_map(|field| {
            field.ident.as_ref().map(|ident| {
                FieldDefinition {
                    name: ident.to_string(),
                    type_name: type_to_string(&field.ty),
                    visibility: parse_visibility(&field.vis),
                }
            })
        })
        .collect();

    Ok(StructDefinition {
        name,
        visibility,
        fields,
        generics,
    })
}

/// Extract enum definition from AST
fn extract_enum_definition(enum_item: &ItemEnum) -> Result<EnumDefinition, String> {
    let name = enum_item.ident.to_string();
    let visibility = parse_visibility(&enum_item.vis);
    let generics = extract_generics(&enum_item.generics);

    let variants = enum_item.variants.iter()
        .map(|variant| {
            let fields = variant.fields.iter()
                .map(|field| type_to_string(&field.ty))
                .collect();

            VariantDefinition {
                name: variant.ident.to_string(),
                fields,
            }
        })
        .collect();

    Ok(EnumDefinition {
        name,
        visibility,
        variants,
        generics,
    })
}

/// Parse visibility modifier
fn parse_visibility(vis: &Visibility) -> VisibilityLevel {
    match vis {
        Visibility::Public(_) => VisibilityLevel::Public,
        Visibility::Restricted(restr) => {
            // Check if it's pub(crate) or pub(super)
            if let Some(ident) = restr.path.get_ident() {
                let ident_str = ident.to_string();
                if ident_str == "crate" {
                    return VisibilityLevel::Crate;
                } else if ident_str == "super" {
                    return VisibilityLevel::Super;
                }
            }
            VisibilityLevel::Private
        }
        Visibility::Inherited => VisibilityLevel::Private,
    }
}

/// Extract generic parameter names
fn extract_generics(generics: &Generics) -> Vec<String> {
    generics.params.iter()
        .filter_map(|param| {
            match param {
                GenericParam::Type(type_param) => {
                    Some(type_param.ident.to_string())
                }
                GenericParam::Lifetime(lifetime_param) => {
                    Some(lifetime_param.lifetime.ident.to_string())
                }
                GenericParam::Const(const_param) => {
                    Some(const_param.ident.to_string())
                }
            }
        })
        .collect()
}

/// Convert Type AST node to string representation
fn type_to_string(ty: &Type) -> String {
    match ty {
        Type::Path(type_path) => {
            type_path.path.segments.iter()
                .map(|seg| seg.ident.to_string())
                .collect::<Vec<_>>()
                .join("::")
        }
        Type::Reference(type_ref) => {
            let mut s = "&".to_string();
            if type_ref.mutability.is_some() {
                s.push_str("mut ");
            }
            s.push_str(&type_to_string(&type_ref.elem));
            s
        }
        Type::Tuple(type_tuple) => {
            let elems: Vec<String> = type_tuple.elems.iter()
                .map(type_to_string)
                .collect();
            format!("({})", elems.join(", "))
        }
        Type::Slice(type_slice) => {
            format!("[{}]", type_to_string(&type_slice.elem))
        }
        _ => "UnknownType".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_function() {
        let source = r#"
            pub fn add(x: i32, y: i32) -> i32 {
                x + y
            }
        "#;

        let parsed = parse_rust_file(source).unwrap();
        assert_eq!(parsed.functions.len(), 1);

        let func = parsed.functions.get("add").unwrap();
        assert_eq!(func.name, "add");
        assert_eq!(func.visibility, VisibilityLevel::Public);
        assert_eq!(func.parameters.len(), 2);
        assert_eq!(func.return_type, "i32");
    }

    #[test]
    fn test_parse_struct() {
        let source = r#"
            pub struct User {
                pub name: String,
                age: u32,
            }
        "#;

        let parsed = parse_rust_file(source).unwrap();
        assert_eq!(parsed.structs.len(), 1);

        let struct_def = parsed.structs.get("User").unwrap();
        assert_eq!(struct_def.name, "User");
        assert_eq!(struct_def.fields.len(), 2);
    }

    #[test]
    fn test_parse_enum() {
        let source = r#"
            pub enum Status {
                Active,
                Inactive,
                Pending,
            }
        "#;

        let parsed = parse_rust_file(source).unwrap();
        assert_eq!(parsed.enums.len(), 1);

        let enum_def = parsed.enums.get("Status").unwrap();
        assert_eq!(enum_def.name, "Status");
        assert_eq!(enum_def.variants.len(), 3);
    }
}
