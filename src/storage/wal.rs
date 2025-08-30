use anyhow::Result;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncWriteExt, AsyncReadExt, AsyncSeekExt, SeekFrom};
use parking_lot::Mutex;
use serde::{Serialize, Deserialize};
use super::page_manager::PageManager;

#[derive(Debug, Serialize, Deserialize)]
pub enum WALEntry {
    PageWrite {
        page_id: u64,
        data: Vec<u8>,
        timestamp: u64,
    },
    Checkpoint {
        timestamp: u64,
    },
    Transaction {
        id: u64,
        operations: Vec<WALEntry>,
        timestamp: u64,
    },
}

pub struct WriteAheadLog {
    log_file: Arc<Mutex<File>>,
    log_path: PathBuf,
    sequence_number: Arc<Mutex<u64>>,
}

impl WriteAheadLog {
    pub async fn new<P: AsRef<Path>>(data_dir: P) -> Result<Self> {
        let log_path = data_dir.as_ref().join("wal.log");
        
        let log_file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(&log_path)
            .await?;
        
        let wal = Self {
            log_file: Arc::new(Mutex::new(log_file)),
            log_path,
            sequence_number: Arc::new(Mutex::new(0)),
        };
        
        wal.load_sequence_number().await?;
        
        Ok(wal)
    }

    async fn load_sequence_number(&self) -> Result<()> {
        let mut file = self.log_file.lock();
        let metadata = file.metadata().await?;
        
        if metadata.len() > 0 {
            file.seek(SeekFrom::Start(0)).await?;
            let mut content = Vec::new();
            file.read_to_end(&mut content).await?;
            
            let mut seq_num = 0u64;
            let mut offset = 0;
            
            while offset < content.len() {
                if let Ok((entry, bytes_read)) = self.deserialize_entry(&content[offset..]) {
                    seq_num += 1;
                    offset += bytes_read;
                } else {
                    break;
                }
            }
            
            *self.sequence_number.lock() = seq_num;
        }
        
        Ok(())
    }

    pub async fn log_write(&self, page_id: u64, data: &[u8]) -> Result<()> {
        let entry = WALEntry::PageWrite {
            page_id,
            data: data.to_vec(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        
        self.append_entry(entry).await
    }

    pub async fn log_transaction(&self, transaction_id: u64, operations: Vec<WALEntry>) -> Result<()> {
        let entry = WALEntry::Transaction {
            id: transaction_id,
            operations,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        
        self.append_entry(entry).await
    }

    pub async fn checkpoint(&self) -> Result<()> {
        let entry = WALEntry::Checkpoint {
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };
        
        self.append_entry(entry).await
    }

    async fn append_entry(&self, entry: WALEntry) -> Result<()> {
        let serialized = self.serialize_entry(&entry)?;
        
        let mut file = self.log_file.lock();
        file.write_all(&serialized).await?;
        
        *self.sequence_number.lock() += 1;
        
        Ok(())
    }

    fn serialize_entry(&self, entry: &WALEntry) -> Result<Vec<u8>> {
        let data = bincode::serialize(entry)?;
        let length = data.len() as u32;
        
        let mut result = Vec::with_capacity(4 + data.len() + 4);
        result.extend_from_slice(&length.to_le_bytes());
        result.extend_from_slice(&data);
        
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(&result);
        let checksum = hasher.finalize();
        result.extend_from_slice(&checksum.to_le_bytes());
        
        Ok(result)
    }

    fn deserialize_entry(&self, data: &[u8]) -> Result<(WALEntry, usize)> {
        if data.len() < 8 {
            anyhow::bail!("Invalid WAL entry: too short");
        }
        
        let length = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        
        if data.len() < 4 + length + 4 {
            anyhow::bail!("Invalid WAL entry: incomplete");
        }
        
        let entry_data = &data[4..4 + length];
        let stored_checksum = u32::from_le_bytes([
            data[4 + length],
            data[4 + length + 1],
            data[4 + length + 2],
            data[4 + length + 3],
        ]);
        
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(&data[..4 + length]);
        let calculated_checksum = hasher.finalize();
        
        if stored_checksum != calculated_checksum {
            anyhow::bail!("WAL entry checksum mismatch");
        }
        
        let entry: WALEntry = bincode::deserialize(entry_data)?;
        Ok((entry, 4 + length + 4))
    }

    pub async fn replay(&self, page_manager: Arc<PageManager>) -> Result<()> {
        let mut file = self.log_file.lock();
        file.seek(SeekFrom::Start(0)).await?;
        
        let mut content = Vec::new();
        file.read_to_end(&mut content).await?;
        drop(file);
        
        let mut offset = 0;
        let mut entries_replayed = 0;
        
        while offset < content.len() {
            if let Ok((entry, bytes_read)) = self.deserialize_entry(&content[offset..]) {
                match entry {
                    WALEntry::PageWrite { page_id, data, .. } => {
                        page_manager.write_page(page_id, data).await?;
                        entries_replayed += 1;
                    }
                    WALEntry::Transaction { operations, .. } => {
                        for op in operations {
                            if let WALEntry::PageWrite { page_id, data, .. } = op {
                                page_manager.write_page(page_id, data).await?;
                            }
                        }
                        entries_replayed += 1;
                    }
                    WALEntry::Checkpoint { .. } => {
                    }
                }
                offset += bytes_read;
            } else {
                break;
            }
        }
        
        tracing::info!("Replayed {} WAL entries", entries_replayed);
        Ok(())
    }

    pub async fn truncate(&self) -> Result<()> {
        let mut file = self.log_file.lock();
        file.set_len(0).await?;
        file.seek(SeekFrom::Start(0)).await?;
        *self.sequence_number.lock() = 0;
        Ok(())
    }

    pub async fn sync(&self) -> Result<()> {
        let mut file = self.log_file.lock();
        file.sync_all().await?;
        Ok(())
    }

    pub async fn is_empty(&self) -> Result<bool> {
        let file = self.log_file.lock();
        let metadata = file.metadata().await?;
        Ok(metadata.len() == 0)
    }
}