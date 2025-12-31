// Signature comparison module for detecting breaking changes

use crate::error::Result;
use syn::Signature;

/// Compare two function signatures to detect breaking changes
pub fn compare_signatures(old_sig: &Signature, new_sig: &Signature) -> Result<ChangeType> {
    // Function name change is breaking
    if old_sig.ident != new_sig.ident {
        return Ok(ChangeType::Breaking(BreakingChange::NameChange));
    }

    // Parameter count change is breaking
    if old_sig.inputs.len() != new_sig.inputs.len() {
        return Ok(ChangeType::Breaking(BreakingChange::ParameterCountChange));
    }

    // Return type change is potentially breaking
    if format!("{:?}", old_sig.output) != format!("{:?}", new_sig.output) {
        return Ok(ChangeType::Breaking(BreakingChange::ReturnTypeChange));
    }

    // Async addition/removal is breaking
    if old_sig.asyncness.is_some() != new_sig.asyncness.is_some() {
        return Ok(ChangeType::Breaking(BreakingChange::AsyncChange));
    }

    // Unsafe addition is breaking
    if old_sig.unsafety.is_some() != new_sig.unsafety.is_some() {
        return Ok(ChangeType::Breaking(BreakingChange::UnsafeChange));
    }

    Ok(ChangeType::NonBreaking)
}

/// Type of change detected
#[derive(Debug, Clone, PartialEq)]
pub enum ChangeType {
    Breaking(BreakingChange),
    NonBreaking,
}

/// Specific breaking change types
#[derive(Debug, Clone, PartialEq)]
pub enum BreakingChange {
    NameChange,
    ParameterCountChange,
    ParameterTypeChange,
    ReturnTypeChange,
    AsyncChange,
    UnsafeChange,
    ConstChange,
    GenericConstraintChange,
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_str;

    fn parse_sig(code: &str) -> Signature {
        let item: syn::ItemFn = parse_str(code).unwrap();
        item.sig
    }

    #[test]
    fn test_identical_signatures() {
        let sig1 = parse_sig("fn test() {}");
        let sig2 = parse_sig("fn test() {}");

        let result = compare_signatures(&sig1, &sig2).unwrap();
        assert_eq!(result, ChangeType::NonBreaking);
    }

    #[test]
    fn test_parameter_addition_is_breaking() {
        let sig1 = parse_sig("fn test(a: i32) {}");
        let sig2 = parse_sig("fn test(a: i32, b: i32) {}");

        let result = compare_signatures(&sig1, &sig2).unwrap();
        assert!(matches!(result, ChangeType::Breaking(_)));
    }
}
