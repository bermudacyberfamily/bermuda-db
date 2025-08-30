use crate::BermudaConfig;
use anyhow::Result;
use std::path::{Path, PathBuf};
use std::fs::{File, OpenOptions};
use std::io::{Read, Write, Seek, SeekFrom};
use std::sync::Arc;
use parking_lot::{Mutex, RwLock};
use memmap2::{MmapMut, MmapOptions};
use lz4_flex::{compress_prepend_size, decompress_size_prepended};
use crc32fast::Hasher;

const PAGE_SIZE: usize = 4096;
const PAGE_HEADER_SIZE: usize = 32;
const MAX_PAGES_PER_FILE: u64 = 1024 * 1024; // 4GB per file

#[derive(Debug)]
pub struct PageManager {
    data_dir: PathBuf,
    page_files: Arc<RwLock<Vec<PageFile>>>,
    free_pages: Arc<Mutex<Vec<u64>>>,
    next_page_id: Arc<Mutex<u64>>,
    config: BermudaConfig,
}

#[derive(Debug)]
struct PageFile {
    file: File,
    mmap: Option<MmapMut>,
    path: PathBuf,
    page_count: u64,
}

#[derive(Debug, Clone)]
struct PageHeader {
    magic: u32,
    page_id: u64,
    data_size: u32,
    compressed: bool,
    checksum: u32,
    timestamp: u64,
    reserved: [u8; 4],
}

impl PageManager {
    pub fn new<P: AsRef<Path>>(data_dir: P, config: &BermudaConfig) -> Result<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        std::fs::create_dir_all(&data_dir)?;
        
        let manager = Self {
            data_dir: data_dir.clone(),
            page_files: Arc::new(RwLock::new(Vec::new())),
            free_pages: Arc::new(Mutex::new(Vec::new())),
            next_page_id: Arc::new(Mutex::new(1)),
            config: config.clone(),
        };
        
        manager.load_existing_files()?;
        
        Ok(manager)
    }

    fn load_existing_files(&self) -> Result<()> {
        let mut page_files = self.page_files.write();
        let mut max_page_id = 0u64;
        
        if let Ok(entries) = std::fs::read_dir(&self.data_dir) {
            for entry in entries {
                let entry = entry?;
                let path = entry.path();
                
                if path.extension() == Some("bdb".as_ref()) {
                    let file = OpenOptions::new()
                        .read(true)
                        .write(true)
                        .create(false)
                        .open(&path)?;
                    
                    let metadata = file.metadata()?;
                    let page_count = metadata.len() / PAGE_SIZE as u64;
                    
                    max_page_id = max_page_id.max(page_count);
                    
                    let page_file = PageFile {
                        file,
                        mmap: None,
                        path,
                        page_count,
                    };
                    
                    page_files.push(page_file);
                }
            }
        }
        
        *self.next_page_id.lock() = max_page_id + 1;
        
        Ok(())
    }

    pub async fn allocate_page(&self) -> Result<u64> {
        if let Some(page_id) = self.free_pages.lock().pop() {
            return Ok(page_id);
        }
        
        let page_id = {
            let mut next_id = self.next_page_id.lock();
            let id = *next_id;
            *next_id += 1;
            id
        };
        
        self.ensure_capacity_for_page(page_id).await?;
        
        Ok(page_id)
    }

    pub async fn deallocate_page(&self, page_id: u64) -> Result<()> {
        self.free_pages.lock().push(page_id);
        Ok(())
    }

    async fn ensure_capacity_for_page(&self, page_id: u64) -> Result<()> {
        let file_index = (page_id / MAX_PAGES_PER_FILE) as usize;
        
        let mut page_files = self.page_files.write();
        
        while page_files.len() <= file_index {
            let file_path = self.data_dir.join(format!("pages_{:04}.bdb", page_files.len()));
            
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(&file_path)?;
            
            let page_file = PageFile {
                file,
                mmap: None,
                path: file_path,
                page_count: 0,
            };
            
            page_files.push(page_file);
        }
        
        Ok(())
    }

    pub async fn read_page(&self, page_id: u64) -> Result<Vec<u8>> {
        let file_index = (page_id / MAX_PAGES_PER_FILE) as usize;
        let page_offset = (page_id % MAX_PAGES_PER_FILE) as usize;
        
        let page_files = self.page_files.read();
        
        if file_index >= page_files.len() {
            anyhow::bail!("Page {} not found", page_id);
        }
        
        drop(page_files);
        
        let mut page_files = self.page_files.write();
        let page_file = &mut page_files[file_index];
        
        let mut file_offset = page_offset * PAGE_SIZE;
        
        let mut file = &page_file.file;
        let mut header_bytes = [0u8; PAGE_HEADER_SIZE];
        
        std::io::Seek::seek(&mut file, SeekFrom::Start(file_offset as u64))?;
        std::io::Read::read_exact(&mut file, &mut header_bytes)?;
        
        let header = self.parse_header(&header_bytes)?;
        
        if header.page_id != page_id {
            anyhow::bail!("Page ID mismatch: expected {}, found {}", page_id, header.page_id);
        }
        
        let mut data = vec![0u8; header.data_size as usize];
        std::io::Read::read_exact(&mut file, &mut data)?;
        
        let mut hasher = Hasher::new();
        hasher.update(&data);
        let calculated_checksum = hasher.finalize();
        
        if calculated_checksum != header.checksum {
            anyhow::bail!("Checksum mismatch for page {}", page_id);
        }
        
        let result = if header.compressed && self.config.compression_enabled {
            decompress_size_prepended(&data)?
        } else {
            data
        };
        
        Ok(result)
    }

    pub async fn write_page(&self, page_id: u64, mut data: Vec<u8>) -> Result<()> {
        let file_index = (page_id / MAX_PAGES_PER_FILE) as usize;
        let page_offset = (page_id % MAX_PAGES_PER_FILE) as usize;
        
        self.ensure_capacity_for_page(page_id).await?;
        
        let compressed = if self.config.compression_enabled && data.len() > 1024 {
            let compressed_data = compress_prepend_size(&data);
            if compressed_data.len() < data.len() {
                data = compressed_data;
                true
            } else {
                false
            }
        } else {
            false
        };
        
        let mut hasher = Hasher::new();
        hasher.update(&data);
        let checksum = hasher.finalize();
        
        let header = PageHeader {
            magic: 0xBEDA_DB01,
            page_id,
            data_size: data.len() as u32,
            compressed,
            checksum,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            reserved: [0; 4],
        };
        
        let header_bytes = self.serialize_header(&header);
        
        let mut page_files = self.page_files.write();
        let page_file = &mut page_files[file_index];
        
        let file_offset = page_offset * PAGE_SIZE;
        
        let mut file = &page_file.file;
        std::io::Seek::seek(&mut file, SeekFrom::Start(file_offset as u64))?;
        std::io::Write::write_all(&mut file, &header_bytes)?;
        std::io::Write::write_all(&mut file, &data)?;
        
        if data.len() + PAGE_HEADER_SIZE < PAGE_SIZE {
            let padding = vec![0u8; PAGE_SIZE - data.len() - PAGE_HEADER_SIZE];
            std::io::Write::write_all(&mut file, &padding)?;
        }
        
        page_file.page_count = page_file.page_count.max(page_offset as u64 + 1);
        
        Ok(())
    }

    fn parse_header(&self, bytes: &[u8]) -> Result<PageHeader> {
        if bytes.len() < PAGE_HEADER_SIZE {
            anyhow::bail!("Invalid header size");
        }
        
        let magic = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if magic != 0xBEDA_DB01 {
            anyhow::bail!("Invalid magic number");
        }
        
        Ok(PageHeader {
            magic,
            page_id: u64::from_le_bytes([
                bytes[4], bytes[5], bytes[6], bytes[7],
                bytes[8], bytes[9], bytes[10], bytes[11],
            ]),
            data_size: u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
            compressed: bytes[16] != 0,
            checksum: u32::from_le_bytes([bytes[17], bytes[18], bytes[19], bytes[20]]),
            timestamp: u64::from_le_bytes([
                bytes[21], bytes[22], bytes[23], bytes[24],
                bytes[25], bytes[26], bytes[27], bytes[28],
            ]),
            reserved: [bytes[29], bytes[30], bytes[31], 0],
        })
    }

    fn serialize_header(&self, header: &PageHeader) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(PAGE_HEADER_SIZE);
        
        bytes.extend_from_slice(&header.magic.to_le_bytes());
        bytes.extend_from_slice(&header.page_id.to_le_bytes());
        bytes.extend_from_slice(&header.data_size.to_le_bytes());
        bytes.push(if header.compressed { 1 } else { 0 });
        bytes.extend_from_slice(&header.checksum.to_le_bytes());
        bytes.extend_from_slice(&header.timestamp.to_le_bytes());
        bytes.extend_from_slice(&header.reserved[..3]);
        
        bytes.resize(PAGE_HEADER_SIZE, 0);
        bytes
    }

    pub async fn sync(&self) -> Result<()> {
        let page_files = self.page_files.read();
        
        for page_file in page_files.iter() {
            page_file.file.sync_all()?;
        }
        
        Ok(())
    }

    pub fn is_healthy(&self) -> bool {
        true
    }
}