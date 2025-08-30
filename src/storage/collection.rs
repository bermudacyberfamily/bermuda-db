use super::{Document, DocumentId};
use super::engine::StorageEngine;
use crate::index::{BTreeIndex, Index};
use anyhow::Result;
use std::sync::Arc;
use serde_json::{Value, Map};
use dashmap::DashMap;
use parking_lot::RwLock;
use tokio::sync::Semaphore;
use futures::future::join_all;

pub struct Collection {
    name: String,
    engine: Arc<StorageEngine>,
    primary_index: Arc<BTreeIndex>,
    secondary_indexes: Arc<DashMap<String, Arc<dyn Index>>>,
    stats: Arc<RwLock<CollectionStats>>,
    write_semaphore: Arc<Semaphore>,
}

#[derive(Debug, Default, Clone)]
pub struct CollectionStats {
    pub document_count: u64,
    pub total_size_bytes: u64,
    pub index_count: usize,
    pub avg_document_size: f64,
    pub read_operations: u64,
    pub write_operations: u64,
    pub delete_operations: u64,
}

#[derive(Debug)]
pub struct InsertResult {
    pub document_id: DocumentId,
    pub inserted: bool,
}

#[derive(Debug)]
pub struct UpdateResult {
    pub modified_count: u64,
    pub matched_count: u64,
}

#[derive(Debug)]
pub struct DeleteResult {
    pub deleted_count: u64,
}

impl Collection {
    pub async fn new(name: &str, engine: Arc<StorageEngine>) -> Result<Self> {
        let primary_index = Arc::new(BTreeIndex::new(format!("{}_primary", name)).await?);
        
        Ok(Self {
            name: name.to_string(),
            engine,
            primary_index,
            secondary_indexes: Arc::new(DashMap::new()),
            stats: Arc::new(RwLock::new(CollectionStats::default())),
            write_semaphore: Arc::new(Semaphore::new(1000)),
        })
    }

    pub async fn insert_one(&self, mut document: Document) -> Result<InsertResult> {
        let _permit = self.write_semaphore.acquire().await?;
        
        let serialized = document.serialize()?;
        let page_id = self.engine.allocate_page().await?;
        
        self.engine.write_page(page_id, serialized).await?;
        
        self.primary_index.insert(document.id.clone(), page_id).await?;
        
        for index in self.secondary_indexes.iter() {
            if let Some(value) = document.get_field(index.key()) {
                index.value().insert_document(&document.id, value).await?;
            }
        }
        
        let mut stats = self.stats.write();
        stats.document_count += 1;
        stats.total_size_bytes += document.size_bytes() as u64;
        stats.write_operations += 1;
        stats.avg_document_size = stats.total_size_bytes as f64 / stats.document_count as f64;
        
        Ok(InsertResult {
            document_id: document.id.clone(),
            inserted: true,
        })
    }

    pub async fn insert_many(&self, documents: Vec<Document>) -> Result<Vec<InsertResult>> {
        let futures = documents.into_iter().map(|doc| self.insert_one(doc));
        let results = join_all(futures).await;
        
        let mut insert_results = Vec::new();
        for result in results {
            insert_results.push(result?);
        }
        
        Ok(insert_results)
    }

    pub async fn find_by_id(&self, id: &DocumentId) -> Result<Option<Document>> {
        let stats = {
            let mut stats = self.stats.write();
            stats.read_operations += 1;
            stats.clone()
        };
        
        if let Some(page_id) = self.primary_index.find(id).await? {
            let data = self.engine.read_page(page_id).await?;
            let document = Document::deserialize(&data)?;
            Ok(Some(document))
        } else {
            Ok(None)
        }
    }

    pub async fn find_one(&self, filter: &Map<String, Value>) -> Result<Option<Document>> {
        let documents = self.find(filter, Some(1)).await?;
        Ok(documents.into_iter().next())
    }

    pub async fn find(&self, filter: &Map<String, Value>, limit: Option<u64>) -> Result<Vec<Document>> {
        let mut stats = self.stats.write();
        stats.read_operations += 1;
        drop(stats);
        
        let candidate_ids = if filter.is_empty() {
            self.primary_index.scan_all().await?
        } else {
            self.find_candidates_by_filter(filter).await?
        };
        
        let mut documents = Vec::new();
        let limit = limit.unwrap_or(u64::MAX);
        
        for (id, page_id) in candidate_ids.into_iter().take(limit as usize) {
            let data = self.engine.read_page(page_id).await?;
            let document = Document::deserialize(&data)?;
            
            if self.matches_filter(&document, filter) {
                documents.push(document);
            }
        }
        
        Ok(documents)
    }

    pub async fn count(&self, filter: &Map<String, Value>) -> Result<u64> {
        if filter.is_empty() {
            let stats = self.stats.read();
            return Ok(stats.document_count);
        }
        
        let documents = self.find(filter, None).await?;
        Ok(documents.len() as u64)
    }

    pub async fn update_one(&self, filter: &Map<String, Value>, update: &Map<String, Value>) -> Result<UpdateResult> {
        let mut matched_count = 0;
        let mut modified_count = 0;
        
        if let Some(mut document) = self.find_one(filter).await? {
            matched_count = 1;
            
            document.update(update.clone());
            
            if let Some(page_id) = self.primary_index.find(&document.id).await? {
                let serialized = document.serialize()?;
                self.engine.write_page(page_id, serialized).await?;
                modified_count = 1;
                
                let mut stats = self.stats.write();
                stats.write_operations += 1;
            }
        }
        
        Ok(UpdateResult {
            matched_count,
            modified_count,
        })
    }

    pub async fn update_many(&self, filter: &Map<String, Value>, update: &Map<String, Value>) -> Result<UpdateResult> {
        let mut matched_count = 0;
        let mut modified_count = 0;
        
        let documents = self.find(filter, None).await?;
        matched_count = documents.len() as u64;
        
        for mut document in documents {
            document.update(update.clone());
            
            if let Some(page_id) = self.primary_index.find(&document.id).await? {
                let serialized = document.serialize()?;
                self.engine.write_page(page_id, serialized).await?;
                modified_count += 1;
            }
        }
        
        let mut stats = self.stats.write();
        stats.write_operations += modified_count;
        
        Ok(UpdateResult {
            matched_count,
            modified_count,
        })
    }

    pub async fn delete_one(&self, filter: &Map<String, Value>) -> Result<DeleteResult> {
        if let Some(document) = self.find_one(filter).await? {
            if let Some(page_id) = self.primary_index.find(&document.id).await? {
                self.engine.deallocate_page(page_id).await?;
                self.primary_index.remove(&document.id).await?;
                
                for index in self.secondary_indexes.iter() {
                    if let Some(value) = document.get_field(index.key()) {
                        index.value().remove_document(&document.id, value).await?;
                    }
                }
                
                let mut stats = self.stats.write();
                stats.document_count -= 1;
                stats.total_size_bytes -= document.size_bytes() as u64;
                stats.delete_operations += 1;
                if stats.document_count > 0 {
                    stats.avg_document_size = stats.total_size_bytes as f64 / stats.document_count as f64;
                }
                
                return Ok(DeleteResult { deleted_count: 1 });
            }
        }
        
        Ok(DeleteResult { deleted_count: 0 })
    }

    pub async fn delete_many(&self, filter: &Map<String, Value>) -> Result<DeleteResult> {
        let documents = self.find(filter, None).await?;
        let mut deleted_count = 0;
        
        for document in documents {
            if let Some(page_id) = self.primary_index.find(&document.id).await? {
                self.engine.deallocate_page(page_id).await?;
                self.primary_index.remove(&document.id).await?;
                
                for index in self.secondary_indexes.iter() {
                    if let Some(value) = document.get_field(index.key()) {
                        index.value().remove_document(&document.id, value).await?;
                    }
                }
                
                deleted_count += 1;
            }
        }
        
        let mut stats = self.stats.write();
        stats.document_count -= deleted_count;
        stats.delete_operations += deleted_count;
        
        Ok(DeleteResult { deleted_count })
    }

    pub async fn create_index(&self, field: &str) -> Result<()> {
        let index = Arc::new(BTreeIndex::new(format!("{}_{}", self.name, field)).await?) as Arc<dyn Index>;
        
        let documents = self.find(&Map::new(), None).await?;
        for document in documents {
            if let Some(value) = document.get_field(field) {
                index.insert_document(&document.id, value).await?;
            }
        }
        
        self.secondary_indexes.insert(field.to_string(), index);
        
        let mut stats = self.stats.write();
        stats.index_count += 1;
        
        Ok(())
    }

    pub async fn drop_index(&self, field: &str) -> Result<bool> {
        if let Some((_, index)) = self.secondary_indexes.remove(field) {
            index.drop().await?;
            
            let mut stats = self.stats.write();
            stats.index_count -= 1;
            
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn list_indexes(&self) -> Vec<String> {
        let mut indexes = vec!["_id".to_string()];
        indexes.extend(self.secondary_indexes.iter().map(|entry| entry.key().clone()));
        indexes
    }

    async fn find_candidates_by_filter(&self, filter: &Map<String, Value>) -> Result<Vec<(DocumentId, u64)>> {
        for (field, value) in filter {
            if let Some(index) = self.secondary_indexes.get(field) {
                return index.find_documents(value).await;
            }
        }
        
        self.primary_index.scan_all().await
    }

    fn matches_filter(&self, document: &Document, filter: &Map<String, Value>) -> bool {
        for (field, expected_value) in filter {
            if let Some(actual_value) = document.get_nested_field(field) {
                if !self.values_match(actual_value, expected_value) {
                    return false;
                }
            } else {
                return false;
            }
        }
        true
    }

    fn values_match(&self, actual: &Value, expected: &Value) -> bool {
        match (actual, expected) {
            (Value::Object(obj), Value::Object(expected_obj)) => {
                for (key, expected_val) in expected_obj {
                    if let Some(actual_val) = obj.get(key) {
                        if !self.values_match(actual_val, expected_val) {
                            return false;
                        }
                    } else {
                        return false;
                    }
                }
                true
            }
            _ => actual == expected,
        }
    }

    pub fn get_stats(&self) -> CollectionStats {
        self.stats.read().clone()
    }

    pub async fn flush(&self) -> Result<()> {
        self.primary_index.flush().await?;
        
        for index in self.secondary_indexes.iter() {
            index.value().flush().await?;
        }
        
        Ok(())
    }

    pub async fn drop(&self) -> Result<()> {
        self.primary_index.drop().await?;
        
        for index in self.secondary_indexes.iter() {
            index.value().drop().await?;
        }
        
        Ok(())
    }
}