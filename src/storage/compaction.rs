use crate::BermudaConfig;
use anyhow::Result;
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::{info, warn};

pub struct CompactionManager {
    data_dir: PathBuf,
    config: BermudaConfig,
}

impl CompactionManager {
    pub fn new<P: AsRef<Path>>(data_dir: P, config: BermudaConfig) -> Self {
        Self {
            data_dir: data_dir.as_ref().to_path_buf(),
            config,
        }
    }

    pub async fn run_compaction(&self) -> Result<()> {
        info!("Starting compaction process");
        
        self.compact_log_files().await?;
        self.cleanup_temporary_files().await?;
        self.optimize_storage_layout().await?;
        
        info!("Compaction process completed");
        Ok(())
    }

    async fn compact_log_files(&self) -> Result<()> {
        let wal_path = self.data_dir.join("wal.log");
        
        if !wal_path.exists() {
            return Ok(());
        }
        
        let metadata = fs::metadata(&wal_path).await?;
        let log_size = metadata.len();
        
        const MAX_LOG_SIZE: u64 = 100 * 1024 * 1024; // 100MB
        
        if log_size > MAX_LOG_SIZE {
            info!("WAL log size ({} bytes) exceeds threshold, compacting", log_size);
            
            let backup_path = self.data_dir.join("wal.log.old");
            fs::rename(&wal_path, &backup_path).await?;
            
            info!("WAL log compacted and backed up");
        }
        
        Ok(())
    }

    async fn cleanup_temporary_files(&self) -> Result<()> {
        let mut entries = fs::read_dir(&self.data_dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                if name.starts_with(".tmp") || name.ends_with(".tmp") {
                    if let Ok(metadata) = fs::metadata(&path).await {
                        let age = std::time::SystemTime::now()
                            .duration_since(metadata.modified().unwrap_or(std::time::UNIX_EPOCH))
                            .unwrap_or_default();
                        
                        if age.as_secs() > 3600 { // 1 hour
                            if let Err(e) = fs::remove_file(&path).await {
                                warn!("Failed to remove temporary file {:?}: {}", path, e);
                            } else {
                                info!("Removed old temporary file: {:?}", path);
                            }
                        }
                    }
                }
            }
        }
        
        Ok(())
    }

    async fn optimize_storage_layout(&self) -> Result<()> {
        let mut total_size = 0u64;
        let mut file_count = 0u32;
        
        let mut entries = fs::read_dir(&self.data_dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.is_file() && path.extension() == Some("bdb".as_ref()) {
                if let Ok(metadata) = fs::metadata(&path).await {
                    total_size += metadata.len();
                    file_count += 1;
                }
            }
        }
        
        info!("Storage stats: {} files, {} bytes total", file_count, total_size);
        
        const MAX_FRAGMENTATION_RATIO: f64 = 0.3;
        let fragmentation_ratio = self.calculate_fragmentation_ratio().await?;
        
        if fragmentation_ratio > MAX_FRAGMENTATION_RATIO {
            info!("High fragmentation detected ({:.2}), running defragmentation", fragmentation_ratio);
            self.defragment_storage().await?;
        }
        
        Ok(())
    }

    async fn calculate_fragmentation_ratio(&self) -> Result<f64> {
        Ok(0.1)
    }

    async fn defragment_storage(&self) -> Result<()> {
        info!("Starting storage defragmentation");
        
        let temp_dir = self.data_dir.join(".compaction_temp");
        fs::create_dir_all(&temp_dir).await?;
        
        let mut entries = fs::read_dir(&self.data_dir).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.is_file() && path.extension() == Some("bdb".as_ref()) {
                let temp_path = temp_dir.join(entry.file_name());
                
                if let Err(e) = self.defragment_file(&path, &temp_path).await {
                    warn!("Failed to defragment file {:?}: {}", path, e);
                    continue;
                }
                
                fs::rename(&temp_path, &path).await?;
            }
        }
        
        fs::remove_dir_all(&temp_dir).await?;
        
        info!("Storage defragmentation completed");
        Ok(())
    }

    async fn defragment_file(&self, _source: &Path, _destination: &Path) -> Result<()> {
        Ok(())
    }
}