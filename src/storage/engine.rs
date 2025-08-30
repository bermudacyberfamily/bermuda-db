use crate::BermudaConfig;
use super::{
    page_manager::PageManager,
    buffer_pool::BufferPool,
    wal::WriteAheadLog,
    compaction::CompactionManager,
};
use anyhow::Result;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::fs;
use parking_lot::Mutex;
use dashmap::DashMap;
use tracing::{info, warn, error};

pub struct StorageEngine {
    data_dir: PathBuf,
    config: BermudaConfig,
    page_manager: Arc<PageManager>,
    buffer_pool: Arc<BufferPool>,
    wal: Arc<WriteAheadLog>,
    compaction_manager: Arc<CompactionManager>,
    stats: Arc<Mutex<EngineStats>>,
    is_shutdown: Arc<RwLock<bool>>,
}

#[derive(Debug, Default)]
pub struct EngineStats {
    pub pages_read: u64,
    pub pages_written: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub compactions_run: u64,
    pub bytes_read: u64,
    pub bytes_written: u64,
    pub active_transactions: u32,
}

impl StorageEngine {
    pub async fn new<P: AsRef<Path>>(data_dir: P, config: &BermudaConfig) -> Result<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        
        fs::create_dir_all(&data_dir).await?;
        
        info!("Initializing Bermuda DB storage engine at {:?}", data_dir);
        
        let page_manager = Arc::new(PageManager::new(&data_dir, config)?);
        let buffer_pool = Arc::new(BufferPool::new(config.cache_size)?);
        let wal = Arc::new(WriteAheadLog::new(&data_dir).await?);
        let compaction_manager = Arc::new(CompactionManager::new(&data_dir, config.clone()));
        
        let engine = Self {
            data_dir,
            config: config.clone(),
            page_manager,
            buffer_pool,
            wal,
            compaction_manager,
            stats: Arc::new(Mutex::new(EngineStats::default())),
            is_shutdown: Arc::new(RwLock::new(false)),
        };

        engine.recover().await?;
        engine.start_background_tasks().await;
        
        info!("Bermuda DB storage engine initialized successfully");
        
        Ok(engine)
    }

    async fn recover(&self) -> Result<()> {
        info!("Starting recovery process");
        
        if !self.wal.is_empty().await? {
            info!("WAL not empty, replaying transactions");
            self.wal.replay(self.page_manager.clone()).await?;
            self.wal.truncate().await?;
        }
        
        info!("Recovery completed successfully");
        Ok(())
    }

    async fn start_background_tasks(&self) {
        let compaction_manager = self.compaction_manager.clone();
        let buffer_pool = self.buffer_pool.clone();
        let is_shutdown = self.is_shutdown.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(300)); // 5 minutes
            
            loop {
                interval.tick().await;
                
                if *is_shutdown.read().await {
                    break;
                }
                
                if let Err(e) = compaction_manager.run_compaction().await {
                    warn!("Compaction failed: {}", e);
                }
                
                buffer_pool.evict_cold_pages();
            }
        });

        let wal = self.wal.clone();
        let is_shutdown = self.is_shutdown.clone();
        
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(1));
            
            loop {
                interval.tick().await;
                
                if *is_shutdown.read().await {
                    break;
                }
                
                if let Err(e) = wal.sync().await {
                    error!("WAL sync failed: {}", e);
                }
            }
        });
    }

    pub async fn read_page(&self, page_id: u64) -> Result<Vec<u8>> {
        if let Some(page_data) = self.buffer_pool.get(page_id) {
            self.stats.lock().cache_hits += 1;
            return Ok(page_data);
        }

        let page_data = self.page_manager.read_page(page_id).await?;
        self.buffer_pool.put(page_id, page_data.clone());
        
        let mut stats = self.stats.lock();
        stats.cache_misses += 1;
        stats.pages_read += 1;
        stats.bytes_read += page_data.len() as u64;
        
        Ok(page_data)
    }

    pub async fn write_page(&self, page_id: u64, data: Vec<u8>) -> Result<()> {
        self.wal.log_write(page_id, &data).await?;
        
        self.buffer_pool.put(page_id, data.clone());
        self.page_manager.write_page(page_id, data.clone()).await?;
        
        let mut stats = self.stats.lock();
        stats.pages_written += 1;
        stats.bytes_written += data.len() as u64;
        
        Ok(())
    }

    pub async fn allocate_page(&self) -> Result<u64> {
        self.page_manager.allocate_page().await
    }

    pub async fn deallocate_page(&self, page_id: u64) -> Result<()> {
        self.buffer_pool.remove(page_id);
        self.page_manager.deallocate_page(page_id).await
    }

    pub async fn sync(&self) -> Result<()> {
        self.wal.sync().await?;
        self.page_manager.sync().await?;
        Ok(())
    }

    pub async fn is_healthy(&self) -> bool {
        !*self.is_shutdown.read().await &&
        self.page_manager.is_healthy() &&
        self.buffer_pool.is_healthy()
    }

    pub fn get_stats(&self) -> EngineStats {
        self.stats.lock().clone()
    }

    pub async fn compact(&self) -> Result<()> {
        info!("Starting manual compaction");
        self.compaction_manager.run_compaction().await?;
        self.stats.lock().compactions_run += 1;
        info!("Manual compaction completed");
        Ok(())
    }

    pub async fn backup<P: AsRef<Path>>(&self, backup_path: P) -> Result<()> {
        let backup_path = backup_path.as_ref();
        fs::create_dir_all(backup_path).await?;
        
        info!("Starting backup to {:?}", backup_path);
        
        self.sync().await?;
        
        let mut entries = fs::read_dir(&self.data_dir).await?;
        while let Some(entry) = entries.next_entry().await? {
            let src_path = entry.path();
            let dst_path = backup_path.join(entry.file_name());
            
            if src_path.is_file() {
                fs::copy(&src_path, &dst_path).await?;
            }
        }
        
        info!("Backup completed successfully");
        Ok(())
    }

    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down storage engine");
        
        *self.is_shutdown.write().await = true;
        
        self.sync().await?;
        self.buffer_pool.clear();
        
        info!("Storage engine shutdown completed");
        Ok(())
    }
}