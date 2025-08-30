# Bermuda DB Configuration Reference

This document provides a comprehensive reference for all Bermuda DB configuration options. Configuration is managed through TOML files and environment variables.

## Configuration File Locations

### Default Locations
- **Linux**: `/etc/bermuda-db/config.toml`
- **macOS**: `/usr/local/etc/bermuda-db/config.toml`  
- **Windows**: `C:\ProgramData\BermudaDB\config.toml`
- **Docker**: `/etc/bermuda-db/config.toml`

### Custom Configuration
```bash
# Specify custom config file
bermuda-db --config /path/to/custom/config.toml

# Using environment variable
export BERMUDA_CONFIG_FILE=/path/to/custom/config.toml
bermuda-db
```

## Configuration Sections

- [Server Configuration](#server-configuration)
- [Storage Configuration](#storage-configuration)
- [Performance Configuration](#performance-configuration)
- [Security Configuration](#security-configuration)
- [Logging Configuration](#logging-configuration)
- [Clustering Configuration](#clustering-configuration)
- [Backup Configuration](#backup-configuration)
- [Monitoring Configuration](#monitoring-configuration)
- [Network Configuration](#network-configuration)

## Complete Configuration Template

```toml
# Complete Bermuda DB Configuration Template
# Copy and modify this template for your deployment

[server]
# Network binding configuration
bind_address = "0.0.0.0"           # IP address to bind to (default: "0.0.0.0")
port = 8080                        # HTTP port for REST API (default: 8080)
websocket_port = 8081             # WebSocket port for real-time features (default: 8081)
admin_port = 8082                 # Administrative interface port (default: 8082)

# TLS/SSL configuration
tls_enabled = false               # Enable TLS encryption (default: false)
tls_cert_path = ""               # Path to TLS certificate file
tls_key_path = ""                # Path to TLS private key file
tls_ca_path = ""                 # Path to CA certificate for client verification
tls_client_auth = "none"         # Client authentication: none, request, require

# HTTP server settings
keep_alive_timeout = 60          # HTTP keep-alive timeout in seconds (default: 60)
request_timeout = 300            # Request timeout in seconds (default: 300)
max_request_size = "10MB"        # Maximum HTTP request size (default: "10MB")
compression_enabled = true       # Enable HTTP response compression (default: true)
compression_level = 6            # Compression level 1-9 (default: 6)

[storage]
# Core storage configuration
data_dir = "/var/lib/bermuda-db"  # Primary data directory (required)
temp_dir = "/tmp/bermuda-db"      # Temporary files directory (default: system temp)
wal_dir = ""                      # Write-ahead log directory (default: same as data_dir)

# Memory management
max_memory = "8GB"               # Maximum memory usage (default: "8GB")
buffer_pool_size = "4GB"         # Buffer pool size (default: 50% of max_memory)
cache_size = "2GB"               # Query cache size (default: 25% of max_memory)

# Storage engine settings
page_size = "4KB"                # Page size: 4KB, 8KB, 16KB, 32KB (default: "4KB")
compression = "lz4"              # Compression: none, lz4, zstd (default: "lz4")
compression_level = 1            # Compression level (default: 1 for lz4, 3 for zstd)
checksum_enabled = true          # Enable page checksums (default: true)
sync_mode = "normal"             # Sync mode: none, normal, full (default: "normal")

# Write-ahead logging
wal_enabled = true               # Enable WAL for durability (default: true)
wal_sync_interval = 1000         # WAL sync interval in ms (default: 1000)
wal_max_size = "1GB"             # Maximum WAL file size (default: "1GB")
wal_backup_count = 3             # Number of WAL backup files (default: 3)

# Compaction settings
compaction_enabled = true        # Enable automatic compaction (default: true)
compaction_threshold = 0.3       # Compaction threshold (0.0-1.0) (default: 0.3)
compaction_schedule = "0 2 * * *" # Cron schedule for compaction (default: daily at 2 AM)
compaction_max_duration = 3600   # Maximum compaction duration in seconds (default: 3600)

[performance]
# Threading configuration
worker_threads = 0               # Number of worker threads (0 = auto) (default: 0)
blocking_threads = 100           # Number of blocking I/O threads (default: 100)
async_tasks_limit = 10000        # Maximum concurrent async tasks (default: 10000)

# Connection management
max_connections = 1000           # Maximum concurrent connections (default: 1000)
connection_timeout = 300         # Connection timeout in seconds (default: 300)
idle_timeout = 1800              # Connection idle timeout in seconds (default: 1800)

# Query execution
query_timeout = 300              # Query timeout in seconds (default: 300)
max_query_complexity = 1000      # Maximum query complexity score (default: 1000)
parallel_queries = true          # Enable parallel query execution (default: true)
max_parallel_workers = 4         # Maximum parallel workers per query (default: 4)

# Caching
query_cache_enabled = true       # Enable query result caching (default: true)
query_cache_ttl = 300           # Query cache TTL in seconds (default: 300)
index_cache_enabled = true       # Enable index caching (default: true)
metadata_cache_ttl = 3600       # Metadata cache TTL in seconds (default: 3600)

# Optimization
auto_analyze_enabled = true      # Enable automatic statistics collection (default: true)
auto_analyze_threshold = 0.1     # Auto-analyze threshold (default: 0.1)
cost_based_optimization = true   # Enable cost-based query optimization (default: true)

[security]
# Authentication
auth_enabled = true              # Enable authentication (default: true)
auth_method = "jwt"              # Authentication method: jwt, basic (default: "jwt")
jwt_secret = ""                  # JWT secret key (required if auth_enabled)
jwt_expiration = 3600            # JWT expiration in seconds (default: 3600)
jwt_refresh_enabled = true       # Enable JWT refresh tokens (default: true)
jwt_refresh_expiration = 604800  # JWT refresh token expiration in seconds (default: 7 days)

# Password security
password_min_length = 8          # Minimum password length (default: 8)
password_hash_rounds = 12        # bcrypt hash rounds (default: 12)
password_require_mixed_case = true  # Require mixed case passwords (default: true)
password_require_numbers = true  # Require numbers in passwords (default: true)
password_require_symbols = false # Require symbols in passwords (default: false)

# Session management
session_timeout = 3600           # Session timeout in seconds (default: 3600)
max_sessions_per_user = 10       # Maximum concurrent sessions per user (default: 10)
session_cleanup_interval = 300   # Session cleanup interval in seconds (default: 300)

# API security
cors_enabled = true              # Enable CORS (default: true)
cors_origins = ["*"]             # Allowed CORS origins (default: ["*"])
cors_methods = ["GET", "POST", "PUT", "DELETE"]  # Allowed CORS methods
cors_headers = ["Content-Type", "Authorization"]  # Allowed CORS headers
rate_limiting_enabled = true     # Enable rate limiting (default: true)
rate_limit_per_minute = 1000     # Requests per minute per IP (default: 1000)

# Encryption
encryption_at_rest = false       # Enable encryption at rest (default: false)
encryption_key_path = ""         # Path to encryption key file
encryption_algorithm = "AES256"  # Encryption algorithm (default: "AES256")

[logging]
# Basic logging configuration
level = "info"                   # Log level: trace, debug, info, warn, error (default: "info")
format = "json"                  # Log format: json, text (default: "json")
timestamp_format = "rfc3339"     # Timestamp format: rfc3339, unix (default: "rfc3339")

# Output configuration
output = "file"                  # Output: stdout, stderr, file (default: "file")
file = "/var/log/bermuda-db/bermuda.log"  # Log file path (required if output = "file")
max_size = "100MB"              # Maximum log file size (default: "100MB")
max_files = 10                  # Maximum number of log files (default: 10)
compress_old_files = true       # Compress old log files (default: true)

# Component-specific logging
[logging.components]
storage = "info"                 # Storage engine log level (default: inherits global)
bql = "info"                     # BQL engine log level (default: inherits global)
network = "warn"                 # Network layer log level (default: inherits global)
auth = "info"                    # Authentication log level (default: inherits global)
backup = "info"                  # Backup system log level (default: inherits global)

# Structured logging fields
[logging.fields]
include_caller = true            # Include caller information (default: true)
include_thread_id = true         # Include thread ID (default: true)
include_request_id = true        # Include request ID for API calls (default: true)

[clustering]
# Cluster configuration
enabled = false                  # Enable clustering (default: false)
node_id = "node1"               # Unique node identifier (required if enabled)
bind_address = "0.0.0.0"        # Cluster communication bind address (default: "0.0.0.0")
cluster_port = 8090             # Cluster communication port (default: 8090)

# Node discovery
discovery_method = "static"      # Discovery method: static, consul, etcd (default: "static")
join_nodes = []                 # List of nodes to join (for static discovery)
consul_address = "127.0.0.1:8500"  # Consul server address (for consul discovery)
etcd_endpoints = ["127.0.0.1:2379"]  # etcd endpoints (for etcd discovery)

# Cluster behavior
replication_factor = 3           # Number of replicas per shard (default: 3)
consistency_level = "quorum"     # Consistency level: one, quorum, all (default: "quorum")
read_preference = "primary"      # Read preference: primary, secondary, nearest (default: "primary")
write_concern = "majority"       # Write concern: one, majority, all (default: "majority")

# Failure detection
heartbeat_interval = 5000        # Heartbeat interval in ms (default: 5000)
failure_detection_timeout = 15000  # Failure detection timeout in ms (default: 15000)
reconnect_interval = 1000        # Reconnection interval in ms (default: 1000)
max_reconnect_attempts = 10      # Maximum reconnection attempts (default: 10)

# Data distribution
sharding_enabled = true          # Enable automatic sharding (default: true)
shard_count = 64                # Number of shards (default: 64)
rebalancing_enabled = true       # Enable automatic rebalancing (default: true)
rebalancing_threshold = 0.2      # Rebalancing threshold (default: 0.2)

[backup]
# Backup configuration
enabled = true                   # Enable automatic backups (default: true)
schedule = "0 2 * * *"          # Cron schedule for backups (default: daily at 2 AM)
destination = "/var/backups/bermuda-db"  # Backup destination directory

# Backup options
compression_enabled = true       # Enable backup compression (default: true)
compression_algorithm = "zstd"   # Compression algorithm: gzip, zstd (default: "zstd")
encryption_enabled = false       # Enable backup encryption (default: false)
encryption_key_path = ""         # Path to backup encryption key

# Retention policy
retention_policy = "time"        # Retention policy: time, count (default: "time")
retention_days = 30             # Retention period in days (default: 30)
retention_count = 100           # Maximum number of backups to keep (default: 100)

# Incremental backups
incremental_enabled = true       # Enable incremental backups (default: true)
full_backup_interval = 7         # Full backup interval in days (default: 7)

# Cloud backup
cloud_provider = "none"          # Cloud provider: none, s3, gcs, azure (default: "none")
cloud_bucket = ""               # Cloud storage bucket name
cloud_region = ""               # Cloud storage region
cloud_credentials_path = ""      # Path to cloud credentials file

# S3-specific settings
[backup.s3]
endpoint = ""                    # S3 endpoint URL (for S3-compatible storage)
access_key_id = ""              # S3 access key ID
secret_access_key = ""          # S3 secret access key
storage_class = "STANDARD_IA"    # S3 storage class

[monitoring]
# Monitoring configuration
enabled = true                   # Enable monitoring (default: true)
metrics_port = 9100             # Metrics endpoint port (default: 9100)
metrics_path = "/metrics"        # Metrics endpoint path (default: "/metrics")
metrics_format = "prometheus"    # Metrics format: prometheus, json (default: "prometheus")

# Health checks
health_check_enabled = true      # Enable health checks (default: true)
health_check_interval = 30       # Health check interval in seconds (default: 30)
health_check_timeout = 10        # Health check timeout in seconds (default: 10)

# Performance monitoring
slow_query_threshold = 1000      # Slow query threshold in ms (default: 1000)
slow_query_log_enabled = true    # Enable slow query logging (default: true)
performance_schema_enabled = true  # Enable performance monitoring (default: true)

# Alerting
alerting_enabled = false         # Enable built-in alerting (default: false)
alert_manager_url = ""          # Alert manager URL
alert_rules_path = ""           # Path to alert rules file

# External monitoring
statsd_enabled = false           # Enable StatsD metrics (default: false)
statsd_address = "127.0.0.1:8125"  # StatsD server address
graphite_enabled = false         # Enable Graphite metrics (default: false)
graphite_address = "127.0.0.1:2003"  # Graphite server address

[network]
# Advanced network configuration
tcp_nodelay = true              # Enable TCP_NODELAY (default: true)
tcp_keepalive = true            # Enable TCP keepalive (default: true)
tcp_keepalive_idle = 600        # TCP keepalive idle time in seconds (default: 600)
tcp_keepalive_interval = 60     # TCP keepalive probe interval in seconds (default: 60)
tcp_keepalive_count = 9         # TCP keepalive probe count (default: 9)

# Socket options
socket_send_buffer = "64KB"     # Socket send buffer size (default: "64KB")
socket_recv_buffer = "64KB"     # Socket receive buffer size (default: "64KB")
socket_reuse_address = true     # Enable SO_REUSEADDR (default: true)
socket_reuse_port = false       # Enable SO_REUSEPORT (default: false)

# Connection pooling
connection_pool_enabled = true   # Enable connection pooling (default: true)
connection_pool_size = 100      # Connection pool size (default: 100)
connection_pool_timeout = 30    # Connection pool timeout in seconds (default: 30)

# Protocol settings
http_version = "1.1"            # HTTP version: 1.1, 2 (default: "1.1")
websocket_ping_interval = 30    # WebSocket ping interval in seconds (default: 30)
websocket_pong_timeout = 10     # WebSocket pong timeout in seconds (default: 10)
```

## Environment Variable Overrides

Any configuration option can be overridden using environment variables with the `BERMUDA_` prefix:

```bash
# Server configuration
export BERMUDA_SERVER_PORT=9080
export BERMUDA_SERVER_BIND_ADDRESS="127.0.0.1"

# Storage configuration  
export BERMUDA_STORAGE_DATA_DIR="/custom/data/path"
export BERMUDA_STORAGE_MAX_MEMORY="16GB"

# Security configuration
export BERMUDA_SECURITY_JWT_SECRET="your-super-secure-secret"
export BERMUDA_SECURITY_AUTH_ENABLED=true

# Nested configuration using double underscores
export BERMUDA_LOGGING_COMPONENTS_STORAGE="debug"
export BERMUDA_BACKUP_S3_ACCESS_KEY_ID="your-access-key"
```

## Configuration Validation

Bermuda DB validates all configuration values on startup:

```bash
# Validate configuration without starting
bermuda-db --config config.toml --validate-config

# Check configuration and show parsed values
bermuda-db --config config.toml --show-config
```

## Performance Tuning Presets

### Development Preset
```toml
[storage]
max_memory = "2GB"
compression = "none"
wal_sync_interval = 5000

[performance]
max_connections = 100
query_timeout = 60

[logging]
level = "debug"
```

### Production Preset
```toml
[storage]
max_memory = "16GB" 
compression = "lz4"
wal_sync_interval = 1000

[performance]
max_connections = 2000
query_timeout = 300
parallel_queries = true

[logging]
level = "info"

[monitoring]
enabled = true
slow_query_log_enabled = true
```

### High-Throughput Preset
```toml
[storage]
max_memory = "32GB"
buffer_pool_size = "24GB"
page_size = "16KB"
compression = "lz4"
sync_mode = "none"

[performance]
worker_threads = 16
max_connections = 5000
parallel_queries = true
max_parallel_workers = 8

[network]
tcp_nodelay = true
socket_send_buffer = "1MB"
socket_recv_buffer = "1MB"
```

## Security Hardening

### Secure Production Configuration
```toml
[server]
bind_address = "127.0.0.1"  # Only local connections
tls_enabled = true
tls_client_auth = "require"

[security]
auth_enabled = true
jwt_expiration = 900  # 15 minutes
password_min_length = 12
password_require_mixed_case = true
password_require_numbers = true
password_require_symbols = true
rate_limiting_enabled = true
rate_limit_per_minute = 100  # Strict rate limiting

[storage]
encryption_at_rest = true

[logging]
level = "warn"  # Reduce log verbosity
[logging.components]
auth = "info"  # Keep auth logging detailed
```

## Troubleshooting Configuration

### Common Configuration Issues

**Out of Memory Errors**:
```toml
[storage]
max_memory = "8GB"  # Increase memory limit
buffer_pool_size = "4GB"  # Adjust buffer pool

[performance]
max_connections = 500  # Reduce connection limit
```

**Slow Query Performance**:
```toml
[performance]
query_timeout = 600  # Increase timeout
parallel_queries = true  # Enable parallelism
max_parallel_workers = 8  # Increase workers

[storage]
page_size = "16KB"  # Larger page size for analytics
```

**High Disk I/O**:
```toml
[storage]
compression = "zstd"  # Better compression
compression_level = 3
wal_sync_interval = 5000  # Less frequent WAL sync

[performance]
auto_analyze_enabled = true  # Better query plans
```

This configuration reference covers all available options in Bermuda DB. For specific use cases or advanced configurations, consult the deployment guide and examples documentation.