use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;
use anyhow::Result;

pub struct BufferPool {
    cache: Arc<RwLock<LRUCache>>,
    max_size: usize,
}

struct LRUCache {
    data: HashMap<u64, CacheEntry>,
    access_order: Vec<u64>,
    current_size: usize,
    max_size: usize,
}

#[derive(Clone)]
struct CacheEntry {
    data: Vec<u8>,
    access_count: u64,
    last_accessed: std::time::Instant,
}

impl BufferPool {
    pub fn new(max_size: usize) -> Result<Self> {
        Ok(Self {
            cache: Arc::new(RwLock::new(LRUCache::new(max_size))),
            max_size,
        })
    }

    pub fn get(&self, page_id: u64) -> Option<Vec<u8>> {
        let mut cache = self.cache.write();
        cache.get(page_id)
    }

    pub fn put(&self, page_id: u64, data: Vec<u8>) {
        let mut cache = self.cache.write();
        cache.put(page_id, data);
    }

    pub fn remove(&self, page_id: u64) -> Option<Vec<u8>> {
        let mut cache = self.cache.write();
        cache.remove(page_id)
    }

    pub fn clear(&self) {
        let mut cache = self.cache.write();
        cache.clear();
    }

    pub fn evict_cold_pages(&self) {
        let mut cache = self.cache.write();
        cache.evict_cold_pages();
    }

    pub fn is_healthy(&self) -> bool {
        let cache = self.cache.read();
        cache.current_size <= cache.max_size
    }

    pub fn get_stats(&self) -> (usize, usize, usize) {
        let cache = self.cache.read();
        (cache.data.len(), cache.current_size, cache.max_size)
    }
}

impl LRUCache {
    fn new(max_size: usize) -> Self {
        Self {
            data: HashMap::new(),
            access_order: Vec::new(),
            current_size: 0,
            max_size,
        }
    }

    fn get(&mut self, page_id: u64) -> Option<Vec<u8>> {
        if let Some(entry) = self.data.get_mut(&page_id) {
            entry.access_count += 1;
            entry.last_accessed = std::time::Instant::now();
            
            self.move_to_front(page_id);
            
            Some(entry.data.clone())
        } else {
            None
        }
    }

    fn put(&mut self, page_id: u64, data: Vec<u8>) {
        let data_size = data.len();
        
        while self.current_size + data_size > self.max_size && !self.access_order.is_empty() {
            self.evict_lru();
        }
        
        if let Some(existing) = self.data.get(&page_id) {
            self.current_size -= existing.data.len();
        } else {
            self.access_order.push(page_id);
        }
        
        let entry = CacheEntry {
            data,
            access_count: 1,
            last_accessed: std::time::Instant::now(),
        };
        
        self.current_size += data_size;
        self.data.insert(page_id, entry);
        self.move_to_front(page_id);
    }

    fn remove(&mut self, page_id: u64) -> Option<Vec<u8>> {
        if let Some(entry) = self.data.remove(&page_id) {
            self.current_size -= entry.data.len();
            self.access_order.retain(|&id| id != page_id);
            Some(entry.data)
        } else {
            None
        }
    }

    fn clear(&mut self) {
        self.data.clear();
        self.access_order.clear();
        self.current_size = 0;
    }

    fn evict_lru(&mut self) {
        if let Some(&page_id) = self.access_order.first() {
            self.remove(page_id);
        }
    }

    fn move_to_front(&mut self, page_id: u64) {
        self.access_order.retain(|&id| id != page_id);
        self.access_order.push(page_id);
    }

    fn evict_cold_pages(&mut self) {
        let now = std::time::Instant::now();
        let cold_threshold = std::time::Duration::from_secs(300); // 5 minutes
        
        let mut to_remove = Vec::new();
        
        for (&page_id, entry) in &self.data {
            if now.duration_since(entry.last_accessed) > cold_threshold && entry.access_count < 2 {
                to_remove.push(page_id);
            }
        }
        
        for page_id in to_remove {
            self.remove(page_id);
        }
    }
}