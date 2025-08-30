use super::{Index, IndexType, IndexStats};
use crate::storage::DocumentId;
use serde_json::Value;
use anyhow::Result;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use ahash::AHashMap;

pub struct HashIndex {
    name: String,
    map: Arc<RwLock<AHashMap<String, u64>>>,
    document_map: Arc<RwLock<AHashMap<DocumentId, String>>>,
    stats: Arc<RwLock<IndexStats>>,
}

impl HashIndex {
    pub fn new(name: &str) -> Result<Self> {
        Ok(Self {
            name: name.to_string(),
            map: Arc::new(RwLock::new(AHashMap::new())),
            document_map: Arc::new(RwLock::new(AHashMap::new())),
            stats: Arc::new(RwLock::new(IndexStats {
                key_count: 0,
                size_bytes: 0,
                height: 1,
                fill_factor: 0.0,
                operations: 0,
            })),
        })
    }

    fn value_to_key(&self, value: &Value) -> String {
        match value {
            Value::Null => "null".to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Number(n) => n.to_string(),
            Value::String(s) => s.clone(),
            Value::Array(_) | Value::Object(_) => {
                use std::hash::{Hash, Hasher};
                let mut hasher = ahash::AHasher::default();
                value.to_string().hash(&mut hasher);
                format!("{:x}", hasher.finish())
            }
        }
    }

    pub fn get_stats(&self) -> IndexStats {
        self.stats.read().clone()
    }
}

#[async_trait]
impl Index for HashIndex {
    async fn insert(&self, key: DocumentId, page_id: u64) -> Result<()> {
        let hash_key = key.to_string();
        
        {
            let mut map = self.map.write();
            let mut document_map = self.document_map.write();
            
            map.insert(hash_key.clone(), page_id);
            document_map.insert(key, hash_key);
        }
        
        let mut stats = self.stats.write();
        stats.key_count += 1;
        stats.operations += 1;
        stats.size_bytes = self.calculate_size();
        stats.fill_factor = stats.key_count as f64 / stats.size_bytes.max(1) as f64;
        
        Ok(())
    }

    async fn remove(&self, key: &DocumentId) -> Result<()> {
        let mut map = self.map.write();
        let mut document_map = self.document_map.write();
        
        if let Some(hash_key) = document_map.remove(key) {
            map.remove(&hash_key);
            
            let mut stats = self.stats.write();
            stats.key_count -= 1;
            stats.operations += 1;
            stats.size_bytes = self.calculate_size();
            stats.fill_factor = stats.key_count as f64 / stats.size_bytes.max(1) as f64;
        }
        
        Ok(())
    }

    async fn find(&self, key: &DocumentId) -> Result<Option<u64>> {
        let map = self.map.read();
        let document_map = self.document_map.read();
        
        if let Some(hash_key) = document_map.get(key) {
            Ok(map.get(hash_key).copied())
        } else {
            Ok(None)
        }
    }

    async fn scan_all(&self) -> Result<Vec<(DocumentId, u64)>> {
        let map = self.map.read();
        let document_map = self.document_map.read();
        
        let mut results = Vec::new();
        
        for (hash_key, &page_id) in map.iter() {
            if let Some(doc_id) = document_map.iter()
                .find(|(_, k)| *k == hash_key)
                .map(|(id, _)| id.clone()) {
                results.push((doc_id, page_id));
            }
        }
        
        Ok(results)
    }

    async fn insert_document(&self, doc_id: &DocumentId, value: &Value) -> Result<()> {
        let hash_key = self.value_to_key(value);
        
        {
            let mut map = self.map.write();
            let mut document_map = self.document_map.write();
            
            if let Some(existing_key) = document_map.get(doc_id) {
                map.remove(existing_key);
            }
            
            map.insert(hash_key.clone(), 0);
            document_map.insert(doc_id.clone(), hash_key);
        }
        
        let mut stats = self.stats.write();
        stats.operations += 1;
        stats.size_bytes = self.calculate_size();
        
        Ok(())
    }

    async fn remove_document(&self, doc_id: &DocumentId, _value: &Value) -> Result<()> {
        self.remove(doc_id).await
    }

    async fn find_documents(&self, value: &Value) -> Result<Vec<(DocumentId, u64)>> {
        let hash_key = self.value_to_key(value);
        let map = self.map.read();
        let document_map = self.document_map.read();
        
        let mut results = Vec::new();
        
        if let Some(&page_id) = map.get(&hash_key) {
            for (doc_id, key) in document_map.iter() {
                if key == &hash_key {
                    results.push((doc_id.clone(), page_id));
                }
            }
        }
        
        Ok(results)
    }

    async fn flush(&self) -> Result<()> {
        Ok(())
    }

    async fn drop(&self) -> Result<()> {
        let mut map = self.map.write();
        let mut document_map = self.document_map.write();
        
        map.clear();
        document_map.clear();
        
        let mut stats = self.stats.write();
        stats.key_count = 0;
        stats.size_bytes = 0;
        
        Ok(())
    }

    fn key(&self) -> &str {
        &self.name
    }

    fn index_type(&self) -> IndexType {
        IndexType::Hash
    }

    fn size_bytes(&self) -> usize {
        self.calculate_size()
    }
}

impl HashIndex {
    fn calculate_size(&self) -> usize {
        let map = self.map.read();
        let document_map = self.document_map.read();
        
        let map_size = map.len() * (std::mem::size_of::<String>() + std::mem::size_of::<u64>());
        let doc_map_size = document_map.len() * (std::mem::size_of::<DocumentId>() + std::mem::size_of::<String>());
        
        map_size + doc_map_size
    }
}