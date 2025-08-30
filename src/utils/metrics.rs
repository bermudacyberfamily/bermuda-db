use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Metrics {
    counters: Arc<RwLock<HashMap<String, AtomicU64>>>,
    gauges: Arc<RwLock<HashMap<String, AtomicU64>>>,
    histograms: Arc<RwLock<HashMap<String, Histogram>>>,
    start_time: Instant,
}

#[derive(Debug)]
pub struct Histogram {
    buckets: Vec<AtomicU64>,
    bucket_bounds: Vec<f64>,
    count: AtomicU64,
    sum: AtomicU64,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            counters: Arc::new(RwLock::new(HashMap::new())),
            gauges: Arc::new(RwLock::new(HashMap::new())),
            histograms: Arc::new(RwLock::new(HashMap::new())),
            start_time: Instant::now(),
        }
    }
    
    pub fn increment_counter(&self, name: &str, value: u64) {
        let counters = self.counters.read();
        if let Some(counter) = counters.get(name) {
            counter.fetch_add(value, Ordering::Relaxed);
        } else {
            drop(counters);
            let mut counters = self.counters.write();
            counters.entry(name.to_string())
                .or_insert_with(|| AtomicU64::new(0))
                .fetch_add(value, Ordering::Relaxed);
        }
    }
    
    pub fn set_gauge(&self, name: &str, value: u64) {
        let gauges = self.gauges.read();
        if let Some(gauge) = gauges.get(name) {
            gauge.store(value, Ordering::Relaxed);
        } else {
            drop(gauges);
            let mut gauges = self.gauges.write();
            gauges.entry(name.to_string())
                .or_insert_with(|| AtomicU64::new(0))
                .store(value, Ordering::Relaxed);
        }
    }
    
    pub fn record_histogram(&self, name: &str, value: f64) {
        let histograms = self.histograms.read();
        if let Some(histogram) = histograms.get(name) {
            histogram.record(value);
        } else {
            drop(histograms);
            let mut histograms = self.histograms.write();
            let histogram = histograms.entry(name.to_string())
                .or_insert_with(|| Histogram::new(Self::default_buckets()));
            histogram.record(value);
        }
    }
    
    pub fn get_counter(&self, name: &str) -> u64 {
        self.counters.read()
            .get(name)
            .map(|c| c.load(Ordering::Relaxed))
            .unwrap_or(0)
    }
    
    pub fn get_gauge(&self, name: &str) -> u64 {
        self.gauges.read()
            .get(name)
            .map(|g| g.load(Ordering::Relaxed))
            .unwrap_or(0)
    }
    
    pub fn get_histogram_stats(&self, name: &str) -> Option<HistogramStats> {
        self.histograms.read()
            .get(name)
            .map(|h| h.stats())
    }
    
    pub fn uptime(&self) -> Duration {
        self.start_time.elapsed()
    }
    
    pub fn snapshot(&self) -> MetricsSnapshot {
        let counters = self.counters.read()
            .iter()
            .map(|(k, v)| (k.clone(), v.load(Ordering::Relaxed)))
            .collect();
        
        let gauges = self.gauges.read()
            .iter()
            .map(|(k, v)| (k.clone(), v.load(Ordering::Relaxed)))
            .collect();
        
        let histograms = self.histograms.read()
            .iter()
            .map(|(k, v)| (k.clone(), v.stats()))
            .collect();
        
        MetricsSnapshot {
            counters,
            gauges,
            histograms,
            uptime: self.uptime(),
        }
    }
    
    fn default_buckets() -> Vec<f64> {
        vec![0.001, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 25.0, 50.0, 100.0]
    }
}

impl Histogram {
    fn new(bucket_bounds: Vec<f64>) -> Self {
        let buckets = bucket_bounds.iter().map(|_| AtomicU64::new(0)).collect();
        
        Self {
            buckets,
            bucket_bounds,
            count: AtomicU64::new(0),
            sum: AtomicU64::new(0),
        }
    }
    
    fn record(&self, value: f64) {
        self.count.fetch_add(1, Ordering::Relaxed);
        self.sum.fetch_add((value * 1000.0) as u64, Ordering::Relaxed); // Store as milliseconds
        
        for (i, &bound) in self.bucket_bounds.iter().enumerate() {
            if value <= bound {
                self.buckets[i].fetch_add(1, Ordering::Relaxed);
                break;
            }
        }
    }
    
    fn stats(&self) -> HistogramStats {
        let count = self.count.load(Ordering::Relaxed);
        let sum = self.sum.load(Ordering::Relaxed) as f64 / 1000.0; // Convert back to seconds
        
        let buckets: Vec<(f64, u64)> = self.bucket_bounds.iter()
            .zip(self.buckets.iter())
            .map(|(&bound, bucket)| (bound, bucket.load(Ordering::Relaxed)))
            .collect();
        
        HistogramStats {
            count,
            sum,
            average: if count > 0 { sum / count as f64 } else { 0.0 },
            buckets,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MetricsSnapshot {
    pub counters: HashMap<String, u64>,
    pub gauges: HashMap<String, u64>,
    pub histograms: HashMap<String, HistogramStats>,
    pub uptime: Duration,
}

#[derive(Debug, Clone)]
pub struct HistogramStats {
    pub count: u64,
    pub sum: f64,
    pub average: f64,
    pub buckets: Vec<(f64, u64)>,
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}