pub mod btree;
pub mod hash;
pub mod text;

use crate::storage::DocumentId;
use serde_json::Value;
use anyhow::Result;
use async_trait::async_trait;

pub use btree::BTreeIndex;
pub use hash::HashIndex;
pub use text::TextIndex;

#[async_trait]
pub trait Index: Send + Sync {
    async fn insert(&self, key: DocumentId, page_id: u64) -> Result<()>;
    async fn remove(&self, key: &DocumentId) -> Result<()>;
    async fn find(&self, key: &DocumentId) -> Result<Option<u64>>;
    async fn scan_all(&self) -> Result<Vec<(DocumentId, u64)>>;
    
    async fn insert_document(&self, doc_id: &DocumentId, value: &Value) -> Result<()>;
    async fn remove_document(&self, doc_id: &DocumentId, value: &Value) -> Result<()>;
    async fn find_documents(&self, value: &Value) -> Result<Vec<(DocumentId, u64)>>;
    
    async fn flush(&self) -> Result<()>;
    async fn drop(&self) -> Result<()>;
    
    fn key(&self) -> &str;
    fn index_type(&self) -> IndexType;
    fn size_bytes(&self) -> usize;
}

#[derive(Debug, Clone, PartialEq)]
pub enum IndexType {
    BTree,
    Hash,
    Text,
    Geospatial,
    Compound,
}

#[derive(Debug, Clone)]
pub struct IndexStats {
    pub key_count: u64,
    pub size_bytes: u64,
    pub height: u32,
    pub fill_factor: f64,
    pub operations: u64,
}

pub fn create_index(name: &str, index_type: IndexType) -> Result<Box<dyn Index>> {
    match index_type {
        IndexType::BTree => Ok(Box::new(BTreeIndex::new_sync(name)?)),
        IndexType::Hash => Ok(Box::new(HashIndex::new(name)?)),
        IndexType::Text => Ok(Box::new(TextIndex::new(name)?)),
        _ => anyhow::bail!("Unsupported index type: {:?}", index_type),
    }
}