use serde::{Deserialize, Serialize};
use serde_json::{Value, Map};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use anyhow::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Document {
    #[serde(rename = "_id")]
    pub id: DocumentId,
    #[serde(rename = "_created_at")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "_updated_at")]
    pub updated_at: DateTime<Utc>,
    #[serde(rename = "_version")]
    pub version: u64,
    #[serde(flatten)]
    pub data: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DocumentId(Uuid);

impl DocumentId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
    
    pub fn from_string(s: &str) -> Result<Self> {
        Ok(Self(Uuid::parse_str(s)?))
    }
    
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
    
    pub fn to_string(&self) -> String {
        self.0.to_string()
    }
}

impl std::fmt::Display for DocumentId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Document {
    pub fn new(data: Map<String, Value>) -> Self {
        let now = Utc::now();
        Self {
            id: DocumentId::new(),
            created_at: now,
            updated_at: now,
            version: 1,
            data,
        }
    }

    pub fn from_json(json: Value) -> Result<Self> {
        match json {
            Value::Object(mut map) => {
                let id = if let Some(id_val) = map.remove("_id") {
                    match id_val {
                        Value::String(s) => DocumentId::from_string(&s)?,
                        _ => DocumentId::new(),
                    }
                } else {
                    DocumentId::new()
                };

                let now = Utc::now();
                let created_at = map.remove("_created_at")
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or(now);
                
                let updated_at = map.remove("_updated_at")
                    .and_then(|v| serde_json::from_value(v).ok())
                    .unwrap_or(now);
                
                let version = map.remove("_version")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(1);

                Ok(Self {
                    id,
                    created_at,
                    updated_at,
                    version,
                    data: map,
                })
            }
            _ => anyhow::bail!("Document must be a JSON object"),
        }
    }

    pub fn to_json(&self) -> Value {
        let mut map = self.data.clone();
        map.insert("_id".to_string(), Value::String(self.id.to_string()));
        map.insert("_created_at".to_string(), serde_json::to_value(&self.created_at).unwrap());
        map.insert("_updated_at".to_string(), serde_json::to_value(&self.updated_at).unwrap());
        map.insert("_version".to_string(), Value::Number(self.version.into()));
        Value::Object(map)
    }

    pub fn update(&mut self, updates: Map<String, Value>) {
        for (key, value) in updates {
            if !key.starts_with('_') {
                self.data.insert(key, value);
            }
        }
        self.updated_at = Utc::now();
        self.version += 1;
    }

    pub fn get_field(&self, field: &str) -> Option<&Value> {
        match field {
            "_id" => Some(&Value::String(self.id.to_string())),
            "_created_at" => Some(&serde_json::to_value(&self.created_at).unwrap()),
            "_updated_at" => Some(&serde_json::to_value(&self.updated_at).unwrap()),
            "_version" => Some(&Value::Number(self.version.into())),
            _ => self.data.get(field),
        }
    }

    pub fn has_field(&self, field: &str) -> bool {
        match field {
            "_id" | "_created_at" | "_updated_at" | "_version" => true,
            _ => self.data.contains_key(field),
        }
    }

    pub fn get_nested_field(&self, path: &str) -> Option<&Value> {
        let parts: Vec<&str> = path.split('.').collect();
        if parts.is_empty() {
            return None;
        }

        let mut current = self.get_field(parts[0])?;
        
        for part in &parts[1..] {
            match current {
                Value::Object(obj) => {
                    current = obj.get(*part)?;
                }
                Value::Array(arr) => {
                    if let Ok(index) = part.parse::<usize>() {
                        current = arr.get(index)?;
                    } else {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        
        Some(current)
    }

    pub fn size_bytes(&self) -> usize {
        bincode::serialized_size(self).unwrap_or(0) as usize
    }

    pub fn serialize(&self) -> Result<Vec<u8>> {
        Ok(bincode::serialize(self)?)
    }

    pub fn deserialize(data: &[u8]) -> Result<Self> {
        Ok(bincode::deserialize(data)?)
    }
}