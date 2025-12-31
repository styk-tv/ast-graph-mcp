//! AST Comparator Module
//!
//! Compares two AST representations to detect:
//! - Breaking changes (signature modifications)
//! - Non-breaking changes (documentation, formatting)
//! - Blast radius impact analysis

use super::parser::{
    FunctionSignature, StructDefinition, EnumDefinition, Parameter,
    VisibilityLevel, ParsedFile,
};
use std::collections::{HashMap, HashSet};

/// Represents the impact level of a change
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImpactLevel {
    Critical,  // Breaking change requiring immediate action
    High,      // Signature change affecting multiple callers
    Medium,    // Internal change with limited impact
    Low,       // Non-breaking change (docs, formatting)
}

/// Detailed change information
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeType {
    FunctionAdded { name: String },
    FunctionRemoved { name: String },
    FunctionModified { name: String, changes: Vec<SignatureChange> },
    StructAdded { name: String },
    StructRemoved { name: String },
    StructModified { name: String, changes: Vec<StructChange> },
    EnumAdded { name: String },
    EnumRemoved { name: String },
    EnumModified { name: String, changes: Vec<EnumChange> },
}

/// Specific function signature changes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureChange {
    ParameterAdded { index: usize, name: String, type_name: String },
    ParameterRemoved { index: usize, name: String },
    ParameterTypeChanged { name: String, old_type: String, new_type: String },
    ReturnTypeChanged { old_type: String, new_type: String },
    VisibilityChanged { old: VisibilityLevel, new: VisibilityLevel },
    AsyncnessChanged { is_async: bool },
    SafetyChanged { is_unsafe: bool },
}

/// Struct-specific changes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructChange {
    FieldAdded { name: String, type_name: String },
    FieldRemoved { name: String },
    FieldTypeChanged { name: String, old_type: String, new_type: String },
    VisibilityChanged { old: VisibilityLevel, new: VisibilityLevel },
}

/// Enum-specific changes
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnumChange {
    VariantAdded { name: String },
    VariantRemoved { name: String },
    VariantFieldsChanged { name: String },
    VisibilityChanged { old: VisibilityLevel, new: VisibilityLevel },
}

/// Complete comparison result
#[derive(Debug)]
pub struct ComparisonResult {
    pub changes: Vec<ChangeType>,
    pub impact_level: ImpactLevel,
    pub breaking_changes: Vec<String>,
    pub affected_symbols: HashSet<String>,
}

/// Blast radius analysis result
#[derive(Debug)]
pub struct BlastRadiusReport {
    pub target_symbol: String,
    pub impact_level: ImpactLevel,
    pub affected_callers: Vec<String>,
    pub signature_changed: bool,
    pub recommendation: String,
}

/// Compare two parsed files and detect changes
pub fn compare_files(old: &ParsedFile, new: &ParsedFile) -> ComparisonResult {
    let mut changes = Vec::new();
    let mut breaking_changes = Vec::new();
    let mut affected_symbols = HashSet::new();

    // Compare functions
    compare_functions(&old.functions, &new.functions, &mut changes, &mut breaking_changes, &mut affected_symbols);

    // Compare structs
    compare_structs(&old.structs, &new.structs, &mut changes, &mut breaking_changes, &mut affected_symbols);

    // Compare enums
    compare_enums(&old.enums, &new.enums, &mut changes, &mut breaking_changes, &mut affected_symbols);

    let impact_level = calculate_impact_level(&changes);

    ComparisonResult {
        changes,
        impact_level,
        breaking_changes,
        affected_symbols,
    }
}

/// Compare function signatures
fn compare_functions(
    old_funcs: &HashMap<String, FunctionSignature>,
    new_funcs: &HashMap<String, FunctionSignature>,
    changes: &mut Vec<ChangeType>,
    breaking_changes: &mut Vec<String>,
    affected_symbols: &mut HashSet<String>,
) {
    // Detect removed functions
    for (name, _) in old_funcs {
        if !new_funcs.contains_key(name) {
            changes.push(ChangeType::FunctionRemoved { name: name.clone() });
            breaking_changes.push(format!("Function '{}' was removed", name));
            affected_symbols.insert(name.clone());
        }
    }

    // Detect added functions
    for (name, _) in new_funcs {
        if !old_funcs.contains_key(name) {
            changes.push(ChangeType::FunctionAdded { name: name.clone() });
        }
    }

    // Detect modified functions
    for (name, old_sig) in old_funcs {
        if let Some(new_sig) = new_funcs.get(name) {
            let sig_changes = compare_function_signatures(old_sig, new_sig);
            if !sig_changes.is_empty() {
                changes.push(ChangeType::FunctionModified {
                    name: name.clone(),
                    changes: sig_changes.clone(),
                });

                // Check if changes are breaking
                for change in &sig_changes {
                    if is_breaking_signature_change(change) {
                        breaking_changes.push(format!("Function '{}' has breaking change: {:?}", name, change));
                        affected_symbols.insert(name.clone());
                    }
                }
            }
        }
    }
}

/// Compare two function signatures
fn compare_function_signatures(old: &FunctionSignature, new: &FunctionSignature) -> Vec<SignatureChange> {
    let mut changes = Vec::new();

    // Check parameter changes
    let old_params = &old.parameters;
    let new_params = &new.parameters;

    // Detect parameter additions/removals
    if old_params.len() != new_params.len() {
        if new_params.len() > old_params.len() {
            for i in old_params.len()..new_params.len() {
                let param = &new_params[i];
                changes.push(SignatureChange::ParameterAdded {
                    index: i,
                    name: param.name.clone(),
                    type_name: param.type_name.clone(),
                });
            }
        } else {
            for i in new_params.len()..old_params.len() {
                let param = &old_params[i];
                changes.push(SignatureChange::ParameterRemoved {
                    index: i,
                    name: param.name.clone(),
                });
            }
        }
    }

    // Detect parameter type changes
    let min_len = old_params.len().min(new_params.len());
    for i in 0..min_len {
        if old_params[i].type_name != new_params[i].type_name {
            changes.push(SignatureChange::ParameterTypeChanged {
                name: old_params[i].name.clone(),
                old_type: old_params[i].type_name.clone(),
                new_type: new_params[i].type_name.clone(),
            });
        }
    }

    // Check return type
    if old.return_type != new.return_type {
        changes.push(SignatureChange::ReturnTypeChanged {
            old_type: old.return_type.clone(),
            new_type: new.return_type.clone(),
        });
    }

    // Check visibility
    if old.visibility != new.visibility {
        changes.push(SignatureChange::VisibilityChanged {
            old: old.visibility.clone(),
            new: new.visibility.clone(),
        });
    }

    // Check asyncness
    if old.is_async != new.is_async {
        changes.push(SignatureChange::AsyncnessChanged {
            is_async: new.is_async,
        });
    }

    // Check safety
    if old.is_unsafe != new.is_unsafe {
        changes.push(SignatureChange::SafetyChanged {
            is_unsafe: new.is_unsafe,
        });
    }

    changes
}

/// Compare struct definitions
fn compare_structs(
    old_structs: &HashMap<String, StructDefinition>,
    new_structs: &HashMap<String, StructDefinition>,
    changes: &mut Vec<ChangeType>,
    breaking_changes: &mut Vec<String>,
    affected_symbols: &mut HashSet<String>,
) {
    // Detect removed structs
    for (name, _) in old_structs {
        if !new_structs.contains_key(name) {
            changes.push(ChangeType::StructRemoved { name: name.clone() });
            breaking_changes.push(format!("Struct '{}' was removed", name));
            affected_symbols.insert(name.clone());
        }
    }

    // Detect added structs
    for (name, _) in new_structs {
        if !old_structs.contains_key(name) {
            changes.push(ChangeType::StructAdded { name: name.clone() });
        }
    }

    // Detect modified structs
    for (name, old_def) in old_structs {
        if let Some(new_def) = new_structs.get(name) {
            let struct_changes = compare_struct_definitions(old_def, new_def);
            if !struct_changes.is_empty() {
                changes.push(ChangeType::StructModified {
                    name: name.clone(),
                    changes: struct_changes.clone(),
                });

                // Check if changes are breaking
                for change in &struct_changes {
                    if is_breaking_struct_change(change) {
                        breaking_changes.push(format!("Struct '{}' has breaking change: {:?}", name, change));
                        affected_symbols.insert(name.clone());
                    }
                }
            }
        }
    }
}

/// Compare struct definitions
fn compare_struct_definitions(old: &StructDefinition, new: &StructDefinition) -> Vec<StructChange> {
    let mut changes = Vec::new();

    let old_fields: HashMap<_, _> = old.fields.iter().map(|f| (&f.name, f)).collect();
    let new_fields: HashMap<_, _> = new.fields.iter().map(|f| (&f.name, f)).collect();

    // Detect removed fields
    for (name, _) in &old_fields {
        if !new_fields.contains_key(name) {
            changes.push(StructChange::FieldRemoved { name: (*name).clone() });
        }
    }

    // Detect added fields
    for (name, field) in &new_fields {
        if !old_fields.contains_key(name) {
            changes.push(StructChange::FieldAdded {
                name: (*name).clone(),
                type_name: field.type_name.clone(),
            });
        }
    }

    // Detect field type changes
    for (name, old_field) in &old_fields {
        if let Some(new_field) = new_fields.get(name) {
            if old_field.type_name != new_field.type_name {
                changes.push(StructChange::FieldTypeChanged {
                    name: (*name).clone(),
                    old_type: old_field.type_name.clone(),
                    new_type: new_field.type_name.clone(),
                });
            }
        }
    }

    // Check visibility
    if old.visibility != new.visibility {
        changes.push(StructChange::VisibilityChanged {
            old: old.visibility.clone(),
            new: new.visibility.clone(),
        });
    }

    changes
}

/// Compare enum definitions
fn compare_enums(
    old_enums: &HashMap<String, EnumDefinition>,
    new_enums: &HashMap<String, EnumDefinition>,
    changes: &mut Vec<ChangeType>,
    breaking_changes: &mut Vec<String>,
    affected_symbols: &mut HashSet<String>,
) {
    // Detect removed enums
    for (name, _) in old_enums {
        if !new_enums.contains_key(name) {
            changes.push(ChangeType::EnumRemoved { name: name.clone() });
            breaking_changes.push(format!("Enum '{}' was removed", name));
            affected_symbols.insert(name.clone());
        }
    }

    // Detect added enums
    for (name, _) in new_enums {
        if !old_enums.contains_key(name) {
            changes.push(ChangeType::EnumAdded { name: name.clone() });
        }
    }

    // Detect modified enums
    for (name, old_def) in old_enums {
        if let Some(new_def) = new_enums.get(name) {
            let enum_changes = compare_enum_definitions(old_def, new_def);
            if !enum_changes.is_empty() {
                changes.push(ChangeType::EnumModified {
                    name: name.clone(),
                    changes: enum_changes.clone(),
                });

                for change in &enum_changes {
                    if is_breaking_enum_change(change) {
                        breaking_changes.push(format!("Enum '{}' has breaking change: {:?}", name, change));
                        affected_symbols.insert(name.clone());
                    }
                }
            }
        }
    }
}

/// Compare enum definitions
fn compare_enum_definitions(old: &EnumDefinition, new: &EnumDefinition) -> Vec<EnumChange> {
    let mut changes = Vec::new();

    let old_variants: HashMap<_, _> = old.variants.iter().map(|v| (&v.name, v)).collect();
    let new_variants: HashMap<_, _> = new.variants.iter().map(|v| (&v.name, v)).collect();

    // Detect removed variants
    for (name, _) in &old_variants {
        if !new_variants.contains_key(name) {
            changes.push(EnumChange::VariantRemoved { name: (*name).clone() });
        }
    }

    // Detect added variants
    for (name, _) in &new_variants {
        if !old_variants.contains_key(name) {
            changes.push(EnumChange::VariantAdded { name: (*name).clone() });
        }
    }

    // Detect variant field changes
    for (name, old_variant) in &old_variants {
        if let Some(new_variant) = new_variants.get(name) {
            if old_variant.fields != new_variant.fields {
                changes.push(EnumChange::VariantFieldsChanged { name: (*name).clone() });
            }
        }
    }

    // Check visibility
    if old.visibility != new.visibility {
        changes.push(EnumChange::VisibilityChanged {
            old: old.visibility.clone(),
            new: new.visibility.clone(),
        });
    }

    changes
}

/// Determine if a signature change is breaking
fn is_breaking_signature_change(change: &SignatureChange) -> bool {
    matches!(change,
        SignatureChange::ParameterAdded { .. } |
        SignatureChange::ParameterRemoved { .. } |
        SignatureChange::ParameterTypeChanged { .. } |
        SignatureChange::ReturnTypeChanged { .. } |
        SignatureChange::AsyncnessChanged { .. } |
        SignatureChange::SafetyChanged { .. }
    )
}

/// Determine if a struct change is breaking
fn is_breaking_struct_change(change: &StructChange) -> bool {
    matches!(change,
        StructChange::FieldRemoved { .. } |
        StructChange::FieldTypeChanged { .. }
    )
}

/// Determine if an enum change is breaking
fn is_breaking_enum_change(change: &EnumChange) -> bool {
    matches!(change,
        EnumChange::VariantRemoved { .. } |
        EnumChange::VariantFieldsChanged { .. }
    )
}

/// Calculate overall impact level
fn calculate_impact_level(changes: &[ChangeType]) -> ImpactLevel {
    let mut has_critical = false;
    let mut has_high = false;
    let mut has_medium = false;

    for change in changes {
        match change {
            ChangeType::FunctionRemoved { .. } |
            ChangeType::StructRemoved { .. } |
            ChangeType::EnumRemoved { .. } => {
                has_critical = true;
            }
            ChangeType::FunctionModified { changes, .. } => {
                if changes.iter().any(is_breaking_signature_change) {
                    has_high = true;
                } else {
                    has_medium = true;
                }
            }
            ChangeType::StructModified { changes, .. } => {
                if changes.iter().any(is_breaking_struct_change) {
                    has_high = true;
                } else {
                    has_medium = true;
                }
            }
            ChangeType::EnumModified { changes, .. } => {
                if changes.iter().any(is_breaking_enum_change) {
                    has_high = true;
                } else {
                    has_medium = true;
                }
            }
            _ => {
                has_medium = true;
            }
        }
    }

    if has_critical {
        ImpactLevel::Critical
    } else if has_high {
        ImpactLevel::High
    } else if has_medium {
        ImpactLevel::Medium
    } else {
        ImpactLevel::Low
    }
}

/// Analyze blast radius for a specific symbol change
pub fn analyze_blast_radius(
    symbol_name: &str,
    result: &ComparisonResult,
    call_graph: &HashMap<String, Vec<String>>, // symbol -> callers
) -> BlastRadiusReport {
    let signature_changed = result.affected_symbols.contains(symbol_name);
    let affected_callers = call_graph.get(symbol_name).cloned().unwrap_or_default();

    let impact_level = if signature_changed {
        match affected_callers.len() {
            0 => ImpactLevel::Low,
            1..=5 => ImpactLevel::Medium,
            6..=20 => ImpactLevel::High,
            _ => ImpactLevel::Critical,
        }
    } else {
        ImpactLevel::Low
    };

    let recommendation = if signature_changed && !affected_callers.is_empty() {
        format!("Update {} call site(s) to match new signature", affected_callers.len())
    } else if signature_changed {
        "No external callers found, change is safe".to_string()
    } else {
        "Non-breaking change, no action required".to_string()
    };

    BlastRadiusReport {
        target_symbol: symbol_name.to_string(),
        impact_level,
        affected_callers,
        signature_changed,
        recommendation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::parser::{parse_rust_file};

    #[test]
    fn test_detect_parameter_addition() {
        let old_code = "pub fn process(id: u64) -> bool { true }";
        let new_code = "pub fn process(id: u64, user_id: u64) -> bool { true }";

        let old_parsed = parse_rust_file(old_code).unwrap();
        let new_parsed = parse_rust_file(new_code).unwrap();

        let result = compare_files(&old_parsed, &new_parsed);
        assert_eq!(result.impact_level, ImpactLevel::High);
        assert!(!result.breaking_changes.is_empty());
    }

    #[test]
    fn test_detect_struct_field_removal() {
        let old_code = "pub struct User { pub name: String, pub age: u32 }";
        let new_code = "pub struct User { pub name: String }";

        let old_parsed = parse_rust_file(old_code).unwrap();
        let new_parsed = parse_rust_file(new_code).unwrap();

        let result = compare_files(&old_parsed, &new_parsed);
        assert!(result.breaking_changes.iter().any(|c| c.contains("breaking change")));
    }
}
