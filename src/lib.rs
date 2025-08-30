pub mod storage;
pub mod index;
pub mod query;
pub mod bql;
pub mod network;
pub mod utils;

use anyhow::Result;
use std::path::Path;

pub use storage::{BermudaDB, Document, Collection};
pub use bql::{BQLParser, BQLQuery, BQLResult};
pub use query::{QueryEngine, QueryResult};

#[derive(Debug, Clone)]
pub struct BermudaConfig {
    pub data_dir: String,
    pub max_memory_usage: usize,
    pub compression_enabled: bool,
    pub cache_size: usize,
    pub thread_pool_size: usize,
    pub max_connections: u32,
    pub port: u16,
}

impl Default for BermudaConfig {
    fn default() -> Self {
        Self {
            data_dir: "bermuda_data".to_string(),
            max_memory_usage: 1024 * 1024 * 1024, // 1GB
            compression_enabled: true,
            cache_size: 100 * 1024 * 1024, // 100MB
            thread_pool_size: num_cpus::get(),
            max_connections: 1000,
            port: 27018,
        }
    }
}

pub async fn create_database<P: AsRef<Path>>(path: P, config: Option<BermudaConfig>) -> Result<BermudaDB> {
    let config = config.unwrap_or_default();
    BermudaDB::new(path, config).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_database_creation() {
        let temp_dir = tempdir().unwrap();
        let db = create_database(temp_dir.path(), None).await.unwrap();
        assert!(db.is_healthy().await);
    }
}