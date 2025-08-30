use super::{Index, IndexType, IndexStats};
use crate::storage::DocumentId;
use serde_json::Value;
use anyhow::Result;
use async_trait::async_trait;
use std::collections::BTreeMap;
use std::sync::Arc;
use parking_lot::RwLock;
use bincode;

pub struct BTreeIndex {
    name: String,
    tree: Arc<RwLock<BTreeMap<IndexKey, u64>>>,
    document_map: Arc<RwLock<BTreeMap<DocumentId, IndexKey>>>,
    stats: Arc<RwLock<IndexStats>>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum IndexKey {
    Null,
    Bool(bool),
    Number(OrderedFloat),
    String(String),
    Array(Vec<IndexKey>),
    Object(BTreeMap<String, IndexKey>),
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct OrderedFloat(f64);

impl Eq for OrderedFloat {}

impl Ord for OrderedFloat {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.partial_cmp(&other.0).unwrap_or(std::cmp::Ordering::Equal)
    }
}

impl From<f64> for OrderedFloat {
    fn from(f: f64) -> Self {
        Self(f)
    }
}

impl From<&Value> for IndexKey {
    fn from(value: &Value) -> Self {
        match value {
            Value::Null => IndexKey::Null,
            Value::Bool(b) => IndexKey::Bool(*b),
            Value::Number(n) => {
                if let Some(f) = n.as_f64() {
                    IndexKey::Number(OrderedFloat(f))
                } else {
                    IndexKey::Number(OrderedFloat(0.0))
                }
            }
            Value::String(s) => IndexKey::String(s.clone()),
            Value::Array(arr) => {
                IndexKey::Array(arr.iter().map(IndexKey::from).collect())
            }
            Value::Object(obj) => {
                let mut map = BTreeMap::new();
                for (k, v) in obj {
                    map.insert(k.clone(), IndexKey::from(v));
                }
                IndexKey::Object(map)
            }
        }
    }
}

impl BTreeIndex {
    pub async fn new(name: String) -> Result<Self> {
        Ok(Self {
            name: name.clone(),
            tree: Arc::new(RwLock::new(BTreeMap::new())),
            document_map: Arc::new(RwLock::new(BTreeMap::new())),
            stats: Arc::new(RwLock::new(IndexStats {
                key_count: 0,
                size_bytes: 0,
                height: 0,
                fill_factor: 0.0,
                operations: 0,
            })),
        })
    }

    pub fn new_sync(name: &str) -> Result<Self> {
        Ok(Self {
            name: name.to_string(),
            tree: Arc::new(RwLock::new(BTreeMap::new())),
            document_map: Arc::new(RwLock::new(BTreeMap::new())),
            stats: Arc::new(RwLock::new(IndexStats {
                key_count: 0,
                size_bytes: 0,
                height: 0,
                fill_factor: 0.0,
                operations: 0,
            })),
        })
    }

    pub fn range_scan(&self, start: &IndexKey, end: &IndexKey) -> Result<Vec<(DocumentId, u64)>> {
        let tree = self.tree.read();
        let document_map = self.document_map.read();
        
        let mut results = Vec::new();
        
        for (key, &page_id) in tree.range(start..=end) {
            if let Some(doc_id) = document_map.iter()
                .find(|(_, k)| *k == key)
                .map(|(id, _)| id.clone()) {
                results.push((doc_id, page_id));
            }
        }
        
        Ok(results)
    }

    pub fn prefix_scan(&self, prefix: &str) -> Result<Vec<(DocumentId, u64)>> {
        let tree = self.tree.read();
        let document_map = self.document_map.read();
        
        let mut results = Vec::new();
        
        for (key, &page_id) in tree.iter() {
            if let IndexKey::String(s) = key {
                if s.starts_with(prefix) {
                    if let Some(doc_id) = document_map.iter()
                        .find(|(_, k)| *k == key)
                        .map(|(id, _)| id.clone()) {
                        results.push((doc_id, page_id));
                    }
                }
            }
        }
        
        Ok(results)
    }

    pub fn get_stats(&self) -> IndexStats {
        self.stats.read().clone()
    }
}

#[async_trait]
impl Index for BTreeIndex {
    async fn insert(&self, key: DocumentId, page_id: u64) -> Result<()> {
        let index_key = IndexKey::String(key.to_string());
        
        {
            let mut tree = self.tree.write();
            let mut document_map = self.document_map.write();
            
            tree.insert(index_key.clone(), page_id);
            document_map.insert(key, index_key);
        }
        
        let mut stats = self.stats.write();
        stats.key_count += 1;
        stats.operations += 1;
        stats.size_bytes = self.calculate_size();
        
        Ok(())
    }

    async fn remove(&self, key: &DocumentId) -> Result<()> {
        let mut tree = self.tree.write();
        let mut document_map = self.document_map.write();
        
        if let Some(index_key) = document_map.remove(key) {
            tree.remove(&index_key);
            
            let mut stats = self.stats.write();
            stats.key_count -= 1;
            stats.operations += 1;
            stats.size_bytes = self.calculate_size();
        }
        
        Ok(())
    }

    async fn find(&self, key: &DocumentId) -> Result<Option<u64>> {
        let tree = self.tree.read();
        let document_map = self.document_map.read();
        
        if let Some(index_key) = document_map.get(key) {
            Ok(tree.get(index_key).copied())
        } else {
            Ok(None)
        }
    }

    async fn scan_all(&self) -> Result<Vec<(DocumentId, u64)>> {
        let tree = self.tree.read();
        let document_map = self.document_map.read();
        
        let mut results = Vec::new();
        
        for (index_key, &page_id) in tree.iter() {
            if let Some(doc_id) = document_map.iter()
                .find(|(_, k)| *k == index_key)
                .map(|(id, _)| id.clone()) {
                results.push((doc_id, page_id));
            }
        }
        
        Ok(results)
    }

    async fn insert_document(&self, doc_id: &DocumentId, value: &Value) -> Result<()> {
        let index_key = IndexKey::from(value);
        
        {
            let mut tree = self.tree.write();
            let mut document_map = self.document_map.write();
            
            if let Some(existing_key) = document_map.get(doc_id) {
                tree.remove(existing_key);
            }
            
            if let Some(page_id) = tree.get(&index_key).copied() {
                tree.insert(index_key.clone(), page_id);
            } else {
                tree.insert(index_key.clone(), 0);
            }
            
            document_map.insert(doc_id.clone(), index_key);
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
        let index_key = IndexKey::from(value);
        let tree = self.tree.read();
        let document_map = self.document_map.read();
        
        let mut results = Vec::new();
        
        for (key, &page_id) in tree.iter() {
            if key == &index_key {
                if let Some(doc_id) = document_map.iter()
                    .find(|(_, k)| *k == key)
                    .map(|(id, _)| id.clone()) {
                    results.push((doc_id, page_id));
                }
            }
        }
        
        Ok(results)
    }

    async fn flush(&self) -> Result<()> {
        Ok(())
    }

    async fn drop(&self) -> Result<()> {
        let mut tree = self.tree.write();
        let mut document_map = self.document_map.write();
        
        tree.clear();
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
        IndexType::BTree
    }

    fn size_bytes(&self) -> usize {
        self.calculate_size()
    }
}

impl BTreeIndex {
    fn calculate_size(&self) -> usize {
        let tree = self.tree.read();
        let document_map = self.document_map.read();
        
        let tree_size = bincode::serialized_size(&*tree).unwrap_or(0) as usize;
        let doc_map_size = bincode::serialized_size(&*document_map).unwrap_or(0) as usize;
        
        tree_size + doc_map_size
    }
}