//! MCP Prompt Handlers
//!
//! Implements prompt templates for common workflows like debugging and refactoring.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use tracing::info;

/// Prompt template
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptTemplate {
    pub name: String,
    pub description: String,
    pub arguments: Vec<PromptArgument>,
    pub template: String,
}

/// Prompt argument
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptArgument {
    pub name: String,
    pub description: String,
    pub required: bool,
}

impl PromptTemplate {
    /// Render the template with provided arguments
    pub fn render(&self, args: &HashMap<String, String>) -> Result<String> {
        let mut output = self.template.clone();

        // Validate required arguments
        for arg in &self.arguments {
            if arg.required && !args.contains_key(&arg.name) {
                return Err(anyhow!("Missing required argument: {}", arg.name));
            }
        }

        // Replace variables
        for (key, value) in args {
            let placeholder = format!("{{{{{}}}}}", key);
            output = output.replace(&placeholder, value);
        }

        Ok(output)
    }
}

/// Prompt handler
pub struct PromptHandler {
    workspace_path: PathBuf,
    templates: HashMap<String, PromptTemplate>,
}

impl PromptHandler {
    /// Create a new prompt handler
    pub fn new(workspace_path: String) -> Result<Self> {
        let path = PathBuf::from(workspace_path);
        if !path.exists() {
            return Err(anyhow!("Workspace path does not exist: {:?}", path));
        }

        let mut handler = Self {
            workspace_path: path,
            templates: HashMap::new(),
        };

        handler.register_builtin_templates();
        Ok(handler)
    }

    /// Register built-in prompt templates
    fn register_builtin_templates(&mut self) {
        // Debug symbol prompt
        self.templates.insert(
            "debug_symbol".to_string(),
            PromptTemplate {
                name: "debug_symbol".to_string(),
                description: "Fetch source code, tests, and dependencies for debugging a symbol".to_string(),
                arguments: vec![
                    PromptArgument {
                        name: "symbol_name".to_string(),
                        description: "Name of the symbol to debug".to_string(),
                        required: true,
                    },
                ],
                template: r#"# Debug Symbol: {{symbol_name}}

Please help me debug the symbol `{{symbol_name}}`.

## Context Needed

1. **Source Code**: Full implementation of `{{symbol_name}}`
   - Resource: `code://{{symbol_name}}/source`

2. **Dependencies**: What does this symbol depend on?
   - Resource: `code://{{symbol_name}}/dependencies`

3. **Unit Tests**: Existing test coverage
   - Look for tests in: `tests/**/{{symbol_name}}*.rs`

4. **Callers**: Who uses this symbol?
   - Resource: `graph://{{symbol_name}}/dependents`

## Analysis Tasks

- Identify potential bugs or edge cases
- Verify test coverage is adequate
- Check for error handling gaps
- Suggest improvements or fixes

## Expected Output

Provide:
1. Summary of what the symbol does
2. List of identified issues (if any)
3. Recommendations for fixes or improvements
4. Additional test cases needed
"#.to_string(),
            },
        );

        // Refactor plan prompt
        self.templates.insert(
            "refactor_plan".to_string(),
            PromptTemplate {
                name: "refactor_plan".to_string(),
                description: "Create a safe refactoring plan for a symbol".to_string(),
                arguments: vec![
                    PromptArgument {
                        name: "symbol_name".to_string(),
                        description: "Name of the symbol to refactor".to_string(),
                        required: true,
                    },
                    PromptArgument {
                        name: "refactor_type".to_string(),
                        description: "Type of refactoring (rename, extract, inline, etc.)".to_string(),
                        required: true,
                    },
                ],
                template: r#"# Refactoring Plan: {{symbol_name}}

**Refactoring Type**: {{refactor_type}}

## Step 1: Understand Current State

Fetch the symbol and all its relationships:

1. **Source Code**
   - Resource: `code://{{symbol_name}}/source`

2. **All Callers**
   - Resource: `graph://{{symbol_name}}/dependents`
   - Tool: `analyze_blast_radius` with `symbol_path: "{{symbol_name}}"`

3. **Dependencies**
   - Resource: `code://{{symbol_name}}/dependencies`

## Step 2: Impact Analysis

Run blast radius analysis:
- Tool: `verify_impact` with proposed changes
- Expected output: List of all affected call sites

## Step 3: Execution Plan

Create a step-by-step plan that:
1. Updates the target symbol
2. Updates ALL dependent call sites
3. Maintains backward compatibility (if required)
4. Includes test updates

## Step 4: Validation

Before committing:
- Tool: `check_syntax` on all modified files
- Run full test suite
- Verify no breaking changes

## Safety Checks

- [ ] All callers identified
- [ ] Signature changes validated
- [ ] Tests updated
- [ ] Documentation updated
- [ ] Backward compatibility maintained (if needed)

## Expected Deliverable

Provide a complete, ordered list of file changes that can be applied atomically.
"#.to_string(),
            },
        );

        // Code review prompt
        self.templates.insert(
            "code_review".to_string(),
            PromptTemplate {
                name: "code_review".to_string(),
                description: "Perform comprehensive code review for a symbol".to_string(),
                arguments: vec![
                    PromptArgument {
                        name: "symbol_name".to_string(),
                        description: "Name of the symbol to review".to_string(),
                        required: true,
                    },
                ],
                template: r#"# Code Review: {{symbol_name}}

## Review Checklist

### 1. Code Quality
- Resource: `code://{{symbol_name}}/source`
- Check for:
  - Clear naming and documentation
  - Proper error handling
  - No code duplication
  - Adherence to style guidelines

### 2. Dependencies
- Resource: `code://{{symbol_name}}/dependencies`
- Verify:
  - Minimal coupling
  - No circular dependencies
  - Appropriate abstraction levels

### 3. Impact Analysis
- Resource: `graph://{{symbol_name}}/dependents`
- Assess:
  - Number of dependents (complexity indicator)
  - Appropriate visibility (public/private)
  - API stability

### 4. Test Coverage
- Look for: `tests/**/{{symbol_name}}*.rs`
- Check:
  - Unit test coverage
  - Edge cases handled
  - Error conditions tested

### 5. Performance
- Consider:
  - Algorithmic complexity
  - Memory usage
  - Potential bottlenecks

## Deliverable

Provide structured feedback:
1. **Strengths**: What's done well
2. **Issues**: Problems found (by severity)
3. **Suggestions**: Improvements to consider
4. **Action Items**: Required changes before approval
"#.to_string(),
            },
        );

        // Feature implementation prompt
        self.templates.insert(
            "implement_feature".to_string(),
            PromptTemplate {
                name: "implement_feature".to_string(),
                description: "Plan and implement a new feature".to_string(),
                arguments: vec![
                    PromptArgument {
                        name: "feature_name".to_string(),
                        description: "Name of the feature to implement".to_string(),
                        required: true,
                    },
                    PromptArgument {
                        name: "description".to_string(),
                        description: "Feature description".to_string(),
                        required: true,
                    },
                ],
                template: r#"# Feature Implementation: {{feature_name}}

**Description**: {{description}}

## Phase 1: Design

1. **Find Similar Patterns**
   - Tool: `find_symbol` with query: related functionality
   - Identify existing patterns to follow

2. **Identify Dependencies**
   - What existing symbols will this feature use?
   - Resource: `code://<dependency>/context_slice?depth=2`

3. **Impact on Existing Code**
   - Tool: `analyze_blast_radius` for any modified symbols
   - Ensure no breaking changes

## Phase 2: Implementation

1. **Create New Symbols**
   - Follow existing code patterns
   - Maintain consistent naming

2. **Validate Syntax**
   - Tool: `check_syntax` as you write code
   - Catch errors early

3. **Update Dependencies**
   - If modifying existing functions
   - Tool: `verify_impact` before committing

## Phase 3: Testing

1. **Unit Tests**
   - Cover all new functionality
   - Test edge cases and errors

2. **Integration Tests**
   - Verify feature works end-to-end
   - Test with existing code

## Phase 4: Documentation

1. **Code Comments**
   - Document public APIs
   - Explain complex logic

2. **Update README/Docs**
   - Add usage examples
   - Update architecture diagrams

## Validation Checklist

- [ ] All new code has syntax validation
- [ ] Blast radius analysis shows safe changes
- [ ] Test coverage > 80%
- [ ] Documentation complete
- [ ] No breaking changes to existing code
"#.to_string(),
            },
        );
    }

    /// List available prompts
    pub async fn list_prompts(&self) -> Result<Value> {
        info!("Listing available prompts");

        let prompts: Vec<_> = self
            .templates
            .values()
            .map(|template| {
                json!({
                    "name": template.name,
                    "description": template.description,
                    "arguments": template.arguments.iter().map(|arg| {
                        json!({
                            "name": arg.name,
                            "description": arg.description,
                            "required": arg.required
                        })
                    }).collect::<Vec<_>>()
                })
            })
            .collect();

        Ok(json!({
            "prompts": prompts
        }))
    }

    /// Get a prompt with arguments
    pub async fn get_prompt(&self, params: &Value) -> Result<Value> {
        let prompt_name = params
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing 'name' parameter"))?;

        let arguments = params
            .get("arguments")
            .and_then(|v| v.as_object())
            .ok_or_else(|| anyhow!("Missing 'arguments' parameter"))?;

        info!(prompt = %prompt_name, "Getting prompt");

        let template = self
            .templates
            .get(prompt_name)
            .ok_or_else(|| anyhow!("Prompt not found: {}", prompt_name))?;

        // Convert arguments to HashMap
        let mut args_map = HashMap::new();
        for (key, value) in arguments {
            if let Some(s) = value.as_str() {
                args_map.insert(key.clone(), s.to_string());
            }
        }

        let rendered = template.render(&args_map)?;

        Ok(json!({
            "description": template.description,
            "messages": [
                {
                    "role": "user",
                    "content": {
                        "type": "text",
                        "text": rendered
                    }
                }
            ]
        }))
    }

    /// Register a custom prompt template
    pub fn register_template(&mut self, template: PromptTemplate) {
        self.templates.insert(template.name.clone(), template);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_template_rendering() {
        let template = PromptTemplate {
            name: "test".to_string(),
            description: "Test template".to_string(),
            arguments: vec![PromptArgument {
                name: "name".to_string(),
                description: "Test name".to_string(),
                required: true,
            }],
            template: "Hello {{name}}!".to_string(),
        };

        let mut args = HashMap::new();
        args.insert("name".to_string(), "World".to_string());

        let result = template.render(&args).unwrap();
        assert_eq!(result, "Hello World!");
    }

    #[test]
    fn test_missing_required_argument() {
        let template = PromptTemplate {
            name: "test".to_string(),
            description: "Test".to_string(),
            arguments: vec![PromptArgument {
                name: "required".to_string(),
                description: "Required arg".to_string(),
                required: true,
            }],
            template: "{{required}}".to_string(),
        };

        let args = HashMap::new();
        let result = template.render(&args);
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_builtin_prompts() {
        let handler = PromptHandler::new(".".to_string()).unwrap();
        let prompts = handler.list_prompts().await.unwrap();

        let prompt_list = prompts["prompts"].as_array().unwrap();
        assert!(prompt_list.len() >= 4); // At least 4 built-in prompts

        // Verify debug_symbol exists
        let debug_prompt = prompt_list
            .iter()
            .find(|p| p["name"] == "debug_symbol");
        assert!(debug_prompt.is_some());
    }
}
