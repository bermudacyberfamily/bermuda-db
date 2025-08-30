use serde_json::Value;
use anyhow::{Result, anyhow};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub enum ValidationRule {
    Required,
    Type(JsonType),
    MinLength(usize),
    MaxLength(usize),
    Pattern(String),
    Range { min: f64, max: f64 },
    OneOf(Vec<Value>),
    Custom(String), // Custom validation function name
}

#[derive(Debug, Clone, PartialEq)]
pub enum JsonType {
    String,
    Number,
    Boolean,
    Array,
    Object,
    Null,
}

#[derive(Debug, Clone)]
pub struct ValidationSchema {
    pub rules: HashMap<String, Vec<ValidationRule>>,
    pub strict: bool, // Disallow unknown fields
}

#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub rule: String,
    pub message: String,
}

pub struct Validator {
    schemas: HashMap<String, ValidationSchema>,
}

impl Validator {
    pub fn new() -> Self {
        Self {
            schemas: HashMap::new(),
        }
    }
    
    pub fn add_schema(&mut self, name: &str, schema: ValidationSchema) {
        self.schemas.insert(name.to_string(), schema);
    }
    
    pub fn validate(&self, schema_name: &str, document: &Value) -> Result<Vec<ValidationError>> {
        let schema = self.schemas.get(schema_name)
            .ok_or_else(|| anyhow!("Schema '{}' not found", schema_name))?;
        
        self.validate_with_schema(schema, document)
    }
    
    fn validate_with_schema(&self, schema: &ValidationSchema, document: &Value) -> Result<Vec<ValidationError>> {
        let mut errors = Vec::new();
        
        if let Value::Object(obj) = document {
            // Validate defined fields
            for (field_name, rules) in &schema.rules {
                let field_value = obj.get(field_name);
                
                for rule in rules {
                    if let Some(error) = self.validate_field(field_name, field_value, rule) {
                        errors.push(error);
                    }
                }
            }
            
            // Check for unknown fields in strict mode
            if schema.strict {
                for field_name in obj.keys() {
                    if !schema.rules.contains_key(field_name) && !field_name.starts_with('_') {
                        errors.push(ValidationError {
                            field: field_name.clone(),
                            rule: "unknown_field".to_string(),
                            message: format!("Unknown field '{}' not allowed in strict mode", field_name),
                        });
                    }
                }
            }
        } else {
            errors.push(ValidationError {
                field: "root".to_string(),
                rule: "type".to_string(),
                message: "Document must be an object".to_string(),
            });
        }
        
        Ok(errors)
    }
    
    fn validate_field(&self, field_name: &str, value: Option<&Value>, rule: &ValidationRule) -> Option<ValidationError> {
        match rule {
            ValidationRule::Required => {
                if value.is_none() || value == Some(&Value::Null) {
                    Some(ValidationError {
                        field: field_name.to_string(),
                        rule: "required".to_string(),
                        message: format!("Field '{}' is required", field_name),
                    })
                } else {
                    None
                }
            }
            ValidationRule::Type(expected_type) => {
                if let Some(val) = value {
                    let actual_type = self.get_json_type(val);
                    if actual_type != *expected_type {
                        Some(ValidationError {
                            field: field_name.to_string(),
                            rule: "type".to_string(),
                            message: format!("Field '{}' expected type {:?}, got {:?}", field_name, expected_type, actual_type),
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            ValidationRule::MinLength(min_len) => {
                if let Some(Value::String(s)) = value {
                    if s.len() < *min_len {
                        Some(ValidationError {
                            field: field_name.to_string(),
                            rule: "min_length".to_string(),
                            message: format!("Field '{}' must be at least {} characters", field_name, min_len),
                        })
                    } else {
                        None
                    }
                } else if let Some(Value::Array(arr)) = value {
                    if arr.len() < *min_len {
                        Some(ValidationError {
                            field: field_name.to_string(),
                            rule: "min_length".to_string(),
                            message: format!("Field '{}' array must have at least {} elements", field_name, min_len),
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            ValidationRule::MaxLength(max_len) => {
                if let Some(Value::String(s)) = value {
                    if s.len() > *max_len {
                        Some(ValidationError {
                            field: field_name.to_string(),
                            rule: "max_length".to_string(),
                            message: format!("Field '{}' must be at most {} characters", field_name, max_len),
                        })
                    } else {
                        None
                    }
                } else if let Some(Value::Array(arr)) = value {
                    if arr.len() > *max_len {
                        Some(ValidationError {
                            field: field_name.to_string(),
                            rule: "max_length".to_string(),
                            message: format!("Field '{}' array must have at most {} elements", field_name, max_len),
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            ValidationRule::Pattern(pattern) => {
                if let Some(Value::String(s)) = value {
                    // Simple pattern matching (could be enhanced with regex)
                    if pattern == "*" || s.contains(pattern) {
                        None
                    } else {
                        Some(ValidationError {
                            field: field_name.to_string(),
                            rule: "pattern".to_string(),
                            message: format!("Field '{}' does not match pattern '{}'", field_name, pattern),
                        })
                    }
                } else {
                    None
                }
            }
            ValidationRule::Range { min, max } => {
                if let Some(Value::Number(n)) = value {
                    if let Some(num) = n.as_f64() {
                        if num < *min || num > *max {
                            Some(ValidationError {
                                field: field_name.to_string(),
                                rule: "range".to_string(),
                                message: format!("Field '{}' must be between {} and {}", field_name, min, max),
                            })
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            ValidationRule::OneOf(allowed_values) => {
                if let Some(val) = value {
                    if allowed_values.contains(val) {
                        None
                    } else {
                        Some(ValidationError {
                            field: field_name.to_string(),
                            rule: "one_of".to_string(),
                            message: format!("Field '{}' must be one of {:?}", field_name, allowed_values),
                        })
                    }
                } else {
                    None
                }
            }
            ValidationRule::Custom(_function_name) => {
                // TODO: Implement custom validation functions
                None
            }
        }
    }
    
    fn get_json_type(&self, value: &Value) -> JsonType {
        match value {
            Value::String(_) => JsonType::String,
            Value::Number(_) => JsonType::Number,
            Value::Bool(_) => JsonType::Boolean,
            Value::Array(_) => JsonType::Array,
            Value::Object(_) => JsonType::Object,
            Value::Null => JsonType::Null,
        }
    }
}

impl Default for Validator {
    fn default() -> Self {
        Self::new()
    }
}

impl ValidationSchema {
    pub fn new() -> Self {
        Self {
            rules: HashMap::new(),
            strict: false,
        }
    }
    
    pub fn strict(mut self) -> Self {
        self.strict = true;
        self
    }
    
    pub fn field(mut self, name: &str, rules: Vec<ValidationRule>) -> Self {
        self.rules.insert(name.to_string(), rules);
        self
    }
    
    pub fn required_string(mut self, name: &str) -> Self {
        self.rules.insert(name.to_string(), vec![
            ValidationRule::Required,
            ValidationRule::Type(JsonType::String),
        ]);
        self
    }
    
    pub fn optional_number(mut self, name: &str) -> Self {
        self.rules.insert(name.to_string(), vec![
            ValidationRule::Type(JsonType::Number),
        ]);
        self
    }
}