pub mod metrics;
pub mod validation;
pub mod compression;

use std::time::{SystemTime, UNIX_EPOCH};

pub fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    const THRESHOLD: f64 = 1024.0;
    
    if bytes == 0 {
        return "0 B".to_string();
    }
    
    let mut size = bytes as f64;
    let mut unit_index = 0;
    
    while size >= THRESHOLD && unit_index < UNITS.len() - 1 {
        size /= THRESHOLD;
        unit_index += 1;
    }
    
    format!("{:.2} {}", size, UNITS[unit_index])
}

pub fn validate_collection_name(name: &str) -> bool {
    !name.is_empty() && 
    name.len() <= 64 &&
    name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') &&
    !name.starts_with('_')
}

pub fn validate_field_name(name: &str) -> bool {
    !name.is_empty() && 
    name.len() <= 255 &&
    !name.contains('$') &&
    !name.starts_with('_') ||
    matches!(name, "_id" | "_created_at" | "_updated_at" | "_version")
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(512), "512.00 B");
        assert_eq!(format_bytes(1024), "1.00 KB");
        assert_eq!(format_bytes(1536), "1.50 KB");
        assert_eq!(format_bytes(1_048_576), "1.00 MB");
    }
    
    #[test]
    fn test_validate_collection_name() {
        assert!(validate_collection_name("users"));
        assert!(validate_collection_name("user_profiles"));
        assert!(validate_collection_name("user-data"));
        assert!(!validate_collection_name(""));
        assert!(!validate_collection_name("_internal"));
        assert!(!validate_collection_name("user$data"));
    }
    
    #[test]
    fn test_validate_field_name() {
        assert!(validate_field_name("name"));
        assert!(validate_field_name("user_name"));
        assert!(validate_field_name("_id"));
        assert!(!validate_field_name(""));
        assert!(!validate_field_name("user$name"));
        assert!(!validate_field_name("_internal"));
    }
}