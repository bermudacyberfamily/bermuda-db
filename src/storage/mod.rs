pub mod engine;
pub mod document;
pub mod collection;
pub mod page_manager;
pub mod buffer_pool;
pub mod wal;
pub mod compaction;

use crate::BermudaConfig;
use anyhow::Result;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use dashmap::DashMap;
use parking_lot::Mutex;

pub use document::Document;
pub use collection::Collection;

use engine::StorageEngine;
use page_manager::PageManager;
use buffer_pool::BufferPool;
use wal::WriteAheadLog;

#[derive(Clone)]
pub struct BermudaDB {
    engine: Arc<StorageEngine>,
    collections: Arc<DashMap<String, Arc<Collection>>>,
    config: BermudaConfig,
    stats: Arc<Mutex<DatabaseStats>>,
}

#[derive(Debug, Default)]
pub struct DatabaseStats {
    pub total_documents: u64,
    pub total_collections: u64,
    pub total_size_bytes: u64,
    pub operations_per_second: f64,
    pub cache_hit_ratio: f64,
    pub uptime_seconds: u64,
}

impl BermudaDB {
    pub async fn new<P: AsRef<Path>>(path: P, config: BermudaConfig) -> Result<Self> {
        let engine = StorageEngine::new(path, &config).await?;
        
        Ok(Self {
            engine: Arc::new(engine),
            collections: Arc::new(DashMap::new()),
            config,
            stats: Arc::new(Mutex::new(DatabaseStats::default())),
        })
    }

    pub async fn create_collection(&self, name: &str) -> Result<Arc<Collection>> {
        let collection = Collection::new(name, self.engine.clone()).await?;
        let collection_arc = Arc::new(collection);
        self.collections.insert(name.to_string(), collection_arc.clone());
        
        let mut stats = self.stats.lock();
        stats.total_collections += 1;
        
        Ok(collection_arc)
    }

    pub fn get_collection(&self, name: &str) -> Option<Arc<Collection>> {
        self.collections.get(name).map(|entry| entry.value().clone())
    }

    pub async fn drop_collection(&self, name: &str) -> Result<bool> {
        if let Some((_, collection)) = self.collections.remove(name) {
            collection.drop().await?;
            let mut stats = self.stats.lock();
            stats.total_collections -= 1;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub async fn list_collections(&self) -> Vec<String> {
        self.collections.iter().map(|entry| entry.key().clone()).collect()
    }

    pub async fn is_healthy(&self) -> bool {
        self.engine.is_healthy().await
    }

    pub fn get_stats(&self) -> DatabaseStats {
        self.stats.lock().clone()
    }

    pub async fn compact(&self) -> Result<()> {
        self.engine.compact().await
    }

    pub async fn backup<P: AsRef<Path>>(&self, backup_path: P) -> Result<()> {
        self.engine.backup(backup_path).await
    }

    pub async fn shutdown(&self) -> Result<()> {
        for collection in self.collections.iter() {
            collection.value().flush().await?;
        }
        self.engine.shutdown().await
    }
}