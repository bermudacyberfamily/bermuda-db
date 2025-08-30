use anyhow::Result;
use lz4_flex::{compress_prepend_size, decompress_size_prepended};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CompressionAlgorithm {
    None,
    LZ4,
    // Future: Zstd, Snappy, etc.
}

pub struct Compressor {
    algorithm: CompressionAlgorithm,
    min_size_threshold: usize,
}

impl Compressor {
    pub fn new(algorithm: CompressionAlgorithm) -> Self {
        Self {
            algorithm,
            min_size_threshold: 1024, // Only compress data larger than 1KB
        }
    }
    
    pub fn with_threshold(mut self, threshold: usize) -> Self {
        self.min_size_threshold = threshold;
        self
    }
    
    pub fn compress(&self, data: &[u8]) -> Result<(Vec<u8>, bool)> {
        if data.len() < self.min_size_threshold {
            return Ok((data.to_vec(), false));
        }
        
        match self.algorithm {
            CompressionAlgorithm::None => Ok((data.to_vec(), false)),
            CompressionAlgorithm::LZ4 => {
                let compressed = compress_prepend_size(data);
                
                // Only use compression if it actually reduces size
                if compressed.len() < data.len() {
                    Ok((compressed, true))
                } else {
                    Ok((data.to_vec(), false))
                }
            }
        }
    }
    
    pub fn decompress(&self, data: &[u8], is_compressed: bool) -> Result<Vec<u8>> {
        if !is_compressed {
            return Ok(data.to_vec());
        }
        
        match self.algorithm {
            CompressionAlgorithm::None => Ok(data.to_vec()),
            CompressionAlgorithm::LZ4 => {
                let decompressed = decompress_size_prepended(data)?;
                Ok(decompressed)
            }
        }
    }
    
    pub fn estimate_compression_ratio(&self, data: &[u8]) -> f64 {
        if data.len() < self.min_size_threshold {
            return 1.0;
        }
        
        match self.algorithm {
            CompressionAlgorithm::None => 1.0,
            CompressionAlgorithm::LZ4 => {
                // Quick estimation without full compression
                let sample_size = (data.len() / 10).max(100).min(1000);
                let sample = &data[..sample_size.min(data.len())];
                
                if let Ok((compressed, _)) = self.compress(sample) {
                    compressed.len() as f64 / sample.len() as f64
                } else {
                    1.0
                }
            }
        }
    }
    
    pub fn algorithm(&self) -> CompressionAlgorithm {
        self.algorithm
    }
    
    pub fn threshold(&self) -> usize {
        self.min_size_threshold
    }
}

impl Default for Compressor {
    fn default() -> Self {
        Self::new(CompressionAlgorithm::LZ4)
    }
}

#[derive(Debug, Clone)]
pub struct CompressionStats {
    pub original_size: u64,
    pub compressed_size: u64,
    pub compression_ratio: f64,
    pub algorithm: CompressionAlgorithm,
    pub compression_time_ms: u64,
    pub decompression_time_ms: u64,
}

impl CompressionStats {
    pub fn new(
        original_size: u64,
        compressed_size: u64,
        algorithm: CompressionAlgorithm,
        compression_time_ms: u64,
    ) -> Self {
        let compression_ratio = if original_size > 0 {
            compressed_size as f64 / original_size as f64
        } else {
            1.0
        };
        
        Self {
            original_size,
            compressed_size,
            compression_ratio,
            algorithm,
            compression_time_ms,
            decompression_time_ms: 0,
        }
    }
    
    pub fn space_saved(&self) -> u64 {
        self.original_size.saturating_sub(self.compressed_size)
    }
    
    pub fn space_saved_percentage(&self) -> f64 {
        if self.original_size > 0 {
            (self.space_saved() as f64 / self.original_size as f64) * 100.0
        } else {
            0.0
        }
    }
}

pub fn auto_select_compression(data: &[u8]) -> CompressionAlgorithm {
    // Simple heuristic for auto-selecting compression algorithm
    if data.len() < 512 {
        return CompressionAlgorithm::None;
    }
    
    // Check for highly compressible patterns
    let mut zero_bytes = 0;
    let mut repeated_bytes = 0;
    let mut prev_byte = None;
    
    for &byte in data.iter().take(1000) { // Sample first 1000 bytes
        if byte == 0 {
            zero_bytes += 1;
        }
        
        if let Some(prev) = prev_byte {
            if prev == byte {
                repeated_bytes += 1;
            }
        }
        prev_byte = Some(byte);
    }
    
    let sample_size = data.len().min(1000);
    let zero_ratio = zero_bytes as f64 / sample_size as f64;
    let repeat_ratio = repeated_bytes as f64 / sample_size as f64;
    
    // If data has high repetition or many zeros, compression will be effective
    if zero_ratio > 0.1 || repeat_ratio > 0.2 {
        CompressionAlgorithm::LZ4
    } else if data.len() > 4096 {
        // For larger data, try compression anyway
        CompressionAlgorithm::LZ4
    } else {
        CompressionAlgorithm::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_compression_none() {
        let compressor = Compressor::new(CompressionAlgorithm::None);
        let data = b"Hello, World!";
        
        let (compressed, is_compressed) = compressor.compress(data).unwrap();
        assert!(!is_compressed);
        assert_eq!(compressed, data);
        
        let decompressed = compressor.decompress(&compressed, is_compressed).unwrap();
        assert_eq!(decompressed, data);
    }
    
    #[test]
    fn test_compression_lz4() {
        let compressor = Compressor::new(CompressionAlgorithm::LZ4).with_threshold(10);
        let data = b"Hello, World! This is a test string that should compress well because it has repeated patterns and words.";
        
        let (compressed, is_compressed) = compressor.compress(data).unwrap();
        println!("Original size: {}, Compressed size: {}, Compressed: {}", data.len(), compressed.len(), is_compressed);
        
        let decompressed = compressor.decompress(&compressed, is_compressed).unwrap();
        assert_eq!(decompressed, data);
    }
    
    #[test]
    fn test_auto_select_compression() {
        let small_data = b"Hi";
        assert_eq!(auto_select_compression(small_data), CompressionAlgorithm::None);
        
        let zero_data = vec![0u8; 2000];
        assert_eq!(auto_select_compression(&zero_data), CompressionAlgorithm::LZ4);
        
        let repeated_data = b"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".repeat(10);
        assert_eq!(auto_select_compression(&repeated_data), CompressionAlgorithm::LZ4);
    }
}