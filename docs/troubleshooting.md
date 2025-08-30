# Bermuda DB Troubleshooting Guide

This guide helps diagnose and resolve common issues with Bermuda DB. It covers installation problems, performance issues, configuration errors, and operational challenges.

## Table of Contents

- [Quick Diagnostics](#quick-diagnostics)
- [Installation Issues](#installation-issues)
- [Configuration Problems](#configuration-problems)
- [Performance Issues](#performance-issues)
- [Connection Problems](#connection-problems)
- [Query Issues](#query-issues)
- [Storage Problems](#storage-problems)
- [Cluster Issues](#cluster-issues)
- [Backup and Recovery](#backup-and-recovery)
- [Monitoring and Logging](#monitoring-and-logging)

## Quick Diagnostics

### Health Check
First, verify that Bermuda DB is running and healthy:

```bash
# Check service status
sudo systemctl status bermuda-db

# Health check via API
curl -f http://localhost:8080/health

# Detailed server information
curl http://localhost:8080/api/admin/info
```

### Log Analysis
Check the logs for error messages:

```bash
# View recent logs
sudo journalctl -u bermuda-db -f

# Or check log file directly
tail -f /var/log/bermuda-db/bermuda.log

# Search for errors
grep -E "(ERROR|FATAL|PANIC)" /var/log/bermuda-db/bermuda.log
```

### Resource Usage
Monitor system resources:

```bash
# Memory and CPU usage
top -p $(pgrep bermuda-db)

# Disk space
df -h /var/lib/bermuda-db

# Open file descriptors
lsof -p $(pgrep bermuda-db) | wc -l
```

## Installation Issues

### Installation Fails with Permission Errors

**Problem**: Installation fails with permission denied errors.

**Symptoms**:
```
permission denied: /var/lib/bermuda-db
failed to create directories
```

**Solution**:
```bash
# Ensure correct permissions during installation
sudo mkdir -p /var/lib/bermuda-db /var/log/bermuda-db
sudo chown bermuda-db:bermuda-db /var/lib/bermuda-db /var/log/bermuda-db

# For manual installation
sudo useradd -r -s /bin/false bermuda-db
sudo mkdir -p /var/lib/bermuda-db
sudo chown bermuda-db:bermuda-db /var/lib/bermuda-db
```

### Service Fails to Start

**Problem**: Bermuda DB service doesn't start after installation.

**Symptoms**:
```
Job for bermuda-db.service failed because the control process exited with error code
```

**Diagnosis**:
```bash
# Check detailed service status
sudo systemctl status bermuda-db -l

# Check system logs
sudo journalctl -u bermuda-db --since "5 minutes ago"

# Test configuration
bermuda-db --config /etc/bermuda-db/config.toml --validate-config
```

**Common Solutions**:
```bash
# Fix configuration file syntax
sudo nano /etc/bermuda-db/config.toml

# Ensure data directory exists and has correct permissions
sudo mkdir -p /var/lib/bermuda-db
sudo chown bermuda-db:bermuda-db /var/lib/bermuda-db

# Check if port is already in use
sudo netstat -tulnp | grep :8080

# Reset service if needed
sudo systemctl daemon-reload
sudo systemctl restart bermuda-db
```

### Docker Container Won't Start

**Problem**: Docker container exits immediately or fails to start.

**Diagnosis**:
```bash
# Check container logs
docker logs bermuda-db

# Run in foreground to see errors
docker run --rm -it bermuda-family/bermuda-db:latest

# Check container health
docker inspect bermuda-db | grep -A 5 Health
```

**Common Solutions**:
```bash
# Ensure volume mounts have correct permissions
sudo chown -R 1000:1000 ./bermuda-data

# Check environment variables
docker run --rm bermuda-family/bermuda-db:latest env

# Use correct user mapping
docker run -d \
  --name bermuda-db \
  --user 1000:1000 \
  -p 8080:8080 \
  -v bermuda-data:/var/lib/bermuda-db \
  bermuda-family/bermuda-db:latest
```

## Configuration Problems

### Invalid Configuration Syntax

**Problem**: Configuration file has syntax errors.

**Symptoms**:
```
TOML parse error at line 15, column 3
invalid configuration value
```

**Diagnosis**:
```bash
# Validate configuration syntax
bermuda-db --config /etc/bermuda-db/config.toml --validate-config

# Show parsed configuration
bermuda-db --config /etc/bermuda-db/config.toml --show-config
```

**Solution**:
```bash
# Check TOML syntax online or with a validator
# Common issues:
# - Missing quotes around strings
# - Incorrect section headers
# - Invalid data types

# Example of correct syntax:
[server]
bind_address = "0.0.0.0"  # Must be quoted
port = 8080               # Number, no quotes

[storage]
max_memory = "8GB"        # Size values must be quoted
```

### Memory Configuration Issues

**Problem**: Database runs out of memory or uses too much memory.

**Symptoms**:
```
out of memory: cannot allocate buffer
killed by SIGKILL (OOM killer)
```

**Solution**:
```toml
# Adjust memory configuration in config.toml
[storage]
max_memory = "4GB"           # Reduce if system has limited RAM
buffer_pool_size = "2GB"     # Should be ~50% of max_memory
cache_size = "1GB"           # Should be ~25% of max_memory

[performance]
max_connections = 500        # Reduce connection limit
```

### Path and Permission Issues

**Problem**: Database cannot access configured paths.

**Symptoms**:
```
failed to open data directory: permission denied
cannot create log file: no such file or directory
```

**Solution**:
```bash
# Create required directories
sudo mkdir -p /var/lib/bermuda-db
sudo mkdir -p /var/log/bermuda-db
sudo mkdir -p /var/backups/bermuda-db

# Set correct ownership
sudo chown -R bermuda-db:bermuda-db /var/lib/bermuda-db
sudo chown -R bermuda-db:bermuda-db /var/log/bermuda-db

# Set correct permissions
sudo chmod 755 /var/lib/bermuda-db
sudo chmod 755 /var/log/bermuda-db
```

## Performance Issues

### Slow Query Performance

**Problem**: Queries are running slower than expected.

**Diagnosis**:
```bash
# Check slow query log
grep "slow query" /var/log/bermuda-db/bermuda.log

# Use EXPLAIN to analyze query plans
curl -X POST http://localhost:8080/api/query/explain \
  -H "Content-Type: application/json" \
  -d '{"query": "SELECT * FROM users WHERE age > 25"}'

# Check index usage
curl http://localhost:8080/api/collections/users/indexes
```

**Solutions**:
```bql
-- Create appropriate indexes
CREATE INDEX idx_users_age ON users (age);
CREATE INDEX idx_users_status_created ON users (status, created_at);

-- Use compound indexes for multi-field queries
CREATE INDEX idx_users_compound ON users (status, age, created_at);

-- For text searches
CREATE TEXT INDEX idx_users_search ON users (name, email);
```

**Configuration Tuning**:
```toml
[performance]
parallel_queries = true
max_parallel_workers = 8
query_cache_enabled = true
query_cache_ttl = 600

[storage]
buffer_pool_size = "8GB"  # Increase if you have RAM available
page_size = "16KB"        # Larger pages for analytical workloads
```

### High Memory Usage

**Problem**: Database consumes more memory than expected.

**Diagnosis**:
```bash
# Check memory usage
curl http://localhost:8080/api/admin/stats | jq '.memory'

# Monitor system memory
free -h
ps aux | grep bermuda-db
```

**Solutions**:
```toml
[storage]
max_memory = "8GB"        # Set explicit memory limit
buffer_pool_size = "4GB"  # Reduce buffer pool if needed
cache_size = "2GB"        # Reduce cache size

[performance]
max_connections = 500     # Reduce connection limit
query_cache_enabled = false  # Disable query cache if not needed
```

### High CPU Usage

**Problem**: Database is using too much CPU.

**Diagnosis**:
```bash
# Monitor CPU usage
top -p $(pgrep bermuda-db)

# Check for expensive queries
curl http://localhost:8080/api/admin/stats | jq '.performance'
```

**Solutions**:
```toml
[performance]
worker_threads = 4        # Limit worker threads
max_parallel_workers = 2  # Reduce parallelism
query_timeout = 60        # Set shorter timeouts

[storage]
compaction_schedule = "0 2 * * SUN"  # Run compaction less frequently
```

### Disk I/O Issues

**Problem**: High disk I/O is affecting performance.

**Diagnosis**:
```bash
# Monitor disk I/O
iotop -p $(pgrep bermuda-db)
iostat -x 1

# Check storage stats
curl http://localhost:8080/api/admin/stats | jq '.storage'
```

**Solutions**:
```toml
[storage]
compression = "lz4"       # Enable compression to reduce I/O
sync_mode = "normal"      # Less frequent fsync calls
wal_sync_interval = 5000  # Reduce WAL sync frequency

# Use faster storage
# - SSD instead of HDD
# - NVMe for high-performance workloads
# - Separate WAL to different disk
wal_dir = "/fast-storage/bermuda-wal"
```

## Connection Problems

### Cannot Connect to Database

**Problem**: Clients cannot connect to the database.

**Symptoms**:
```
connection refused
connection timeout
unable to connect to bermuda-db
```

**Diagnosis**:
```bash
# Check if service is running
sudo systemctl status bermuda-db

# Check if port is open
sudo netstat -tulnp | grep :8080
nmap -p 8080 localhost

# Check firewall
sudo ufw status
sudo firewall-cmd --list-ports

# Test local connection
curl http://localhost:8080/health
```

**Solutions**:
```bash
# Start service if not running
sudo systemctl start bermuda-db

# Open firewall ports
sudo ufw allow 8080/tcp
sudo firewall-cmd --permanent --add-port=8080/tcp
sudo firewall-cmd --reload

# Check bind address configuration
[server]
bind_address = "0.0.0.0"  # Accept connections from any IP
port = 8080
```

### Authentication Failures

**Problem**: Authentication is failing for valid users.

**Symptoms**:
```
authentication failed
invalid token
unauthorized access
```

**Diagnosis**:
```bash
# Check auth configuration
grep -A 10 "\[security\]" /etc/bermuda-db/config.toml

# Test login endpoint
curl -X POST http://localhost:8080/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"username": "admin", "password": "password"}'
```

**Solutions**:
```toml
[security]
auth_enabled = true
jwt_secret = "your-secure-secret-key-at-least-32-characters"
jwt_expiration = 3600
```

```bash
# Create admin user if needed
bermuda-db user create admin --password secure-password --role administrator

# Reset JWT secret
bermuda-db admin reset-jwt-secret
```

### Connection Pool Exhaustion

**Problem**: Running out of available connections.

**Symptoms**:
```
maximum connections reached
connection pool exhausted
too many connections
```

**Diagnosis**:
```bash
# Check connection count
curl http://localhost:8080/api/admin/stats | jq '.performance.active_connections'

# Monitor connections over time
watch 'curl -s http://localhost:8080/api/admin/stats | jq .performance.active_connections'
```

**Solutions**:
```toml
[performance]
max_connections = 2000    # Increase connection limit
connection_timeout = 60   # Reduce connection timeout
idle_timeout = 300        # Reduce idle timeout

# Enable connection pooling on client side
# Close connections properly in application code
```

## Query Issues

### BQL Syntax Errors

**Problem**: BQL queries fail with syntax errors.

**Symptoms**:
```
BQL parse error at line 1, column 15
unexpected token 'FROM'
invalid expression
```

**Diagnosis**:
```bash
# Test query in web interface for better error messages
# Or use API to get detailed error info

curl -X POST http://localhost:8080/api/query \
  -H "Content-Type: application/json" \
  -d '{"query": "SELECT * FROM users WHERE age >"}'
```

**Common Solutions**:
```bql
-- Correct syntax examples

-- Simple SELECT
SELECT name, email FROM users WHERE age > 25;

-- JOIN syntax
SELECT u.name, o.total
FROM users u
JOIN orders o ON u._id = o.user_id;

-- Nested field access
SELECT name, profile.address.city FROM users;

-- Array operations
SELECT * FROM products WHERE tags CONTAINS "featured";
```

### Query Timeout

**Problem**: Queries are timing out before completion.

**Symptoms**:
```
query timeout exceeded
operation timed out after 300 seconds
```

**Solutions**:
```toml
# Increase query timeout
[performance]
query_timeout = 600       # 10 minutes
max_query_complexity = 2000  # Allow more complex queries
```

```bql
-- Optimize queries
-- Add appropriate indexes
CREATE INDEX idx_orders_date ON orders (created_at);

-- Limit result sets
SELECT * FROM large_table 
WHERE created_at >= DATE_SUB(NOW(), INTERVAL 7 DAY)
LIMIT 1000;

-- Use pagination
SELECT * FROM users 
ORDER BY created_at 
LIMIT 100 OFFSET 0;
```

### Aggregation Performance

**Problem**: Aggregation queries are slow.

**Solutions**:
```bql
-- Use pipeline aggregation for better performance
PIPELINE FROM orders
| MATCH status = "completed"
| GROUP BY customer_id {
    total_orders: COUNT(*),
    total_spent: SUM(amount)
  }
| SORT total_spent DESC
| LIMIT 100;

-- Create indexes for GROUP BY fields
CREATE INDEX idx_orders_status_customer ON orders (status, customer_id);
```

## Storage Problems

### Disk Space Issues

**Problem**: Running out of disk space.

**Symptoms**:
```
no space left on device
disk full
write failed: disk quota exceeded
```

**Diagnosis**:
```bash
# Check disk usage
df -h /var/lib/bermuda-db
du -sh /var/lib/bermuda-db/*

# Check for large log files
find /var/log/bermuda-db -name "*.log" -size +100M
```

**Solutions**:
```bash
# Clean up old backups
find /var/backups/bermuda-db -name "*.tar.gz" -mtime +30 -delete

# Compress old log files
gzip /var/log/bermuda-db/*.log.old

# Run manual compaction
curl -X POST http://localhost:8080/api/admin/compact

# Move data to larger disk
sudo systemctl stop bermuda-db
sudo rsync -av /var/lib/bermuda-db/ /new-storage/bermuda-db/
# Update config.toml with new path
sudo systemctl start bermuda-db
```

**Configuration**:
```toml
[storage]
compression = "zstd"      # Better compression
compression_level = 3

[logging]
max_size = "50MB"        # Smaller log files
max_files = 5           # Keep fewer log files

[backup]
compression_enabled = true
retention_days = 14     # Keep backups for shorter time
```

### Data Corruption

**Problem**: Database reports data corruption errors.

**Symptoms**:
```
checksum mismatch
corrupted page detected
data integrity violation
```

**Diagnosis**:
```bash
# Run integrity check
bermuda-db admin check-integrity --path /var/lib/bermuda-db

# Check system logs for hardware errors
dmesg | grep -i "error\|fail"
```

**Recovery**:
```bash
# Stop database
sudo systemctl stop bermuda-db

# Restore from backup
bermuda-db restore --backup-path /var/backups/bermuda-db/latest.tar.gz

# Or repair if possible
bermuda-db admin repair --path /var/lib/bermuda-db

# Start database
sudo systemctl start bermuda-db
```

**Prevention**:
```toml
[storage]
checksum_enabled = true    # Enable page checksums
sync_mode = "full"        # Ensure data durability

[backup]
enabled = true
schedule = "0 */6 * * *"  # Backup every 6 hours
```

### WAL (Write-Ahead Log) Issues

**Problem**: WAL files are growing too large or causing issues.

**Symptoms**:
```
WAL file too large
cannot write to WAL
WAL corruption detected
```

**Solutions**:
```bash
# Check WAL directory
ls -lah /var/lib/bermuda-db/wal/

# Manual WAL checkpoint
curl -X POST http://localhost:8080/api/admin/checkpoint
```

**Configuration**:
```toml
[storage]
wal_max_size = "1GB"      # Limit WAL file size
wal_sync_interval = 1000  # Sync more frequently
wal_backup_count = 5      # Keep more backup WAL files
```

## Cluster Issues

### Node Communication Problems

**Problem**: Cluster nodes cannot communicate with each other.

**Symptoms**:
```
node unreachable
cluster partition detected
replication failed
```

**Diagnosis**:
```bash
# Check cluster status
curl http://localhost:8080/api/admin/cluster/status

# Test connectivity between nodes
nc -zv node2.example.com 8090
ping node2.example.com

# Check firewall rules
sudo ufw status
```

**Solutions**:
```bash
# Open cluster communication ports
sudo ufw allow 8090/tcp

# Check network configuration
[clustering]
cluster_port = 8090
bind_address = "0.0.0.0"
join_nodes = [
  "node1.example.com:8090",
  "node2.example.com:8090"
]
```

### Split Brain Scenarios

**Problem**: Cluster experiences a split-brain situation.

**Symptoms**:
```
multiple masters detected
cluster inconsistency
conflicting writes
```

**Recovery**:
```bash
# Stop all nodes except one
sudo systemctl stop bermuda-db  # on secondary nodes

# Recover from designated master
curl -X POST http://master:8080/api/admin/cluster/force-recovery

# Restart secondary nodes one by one
sudo systemctl start bermuda-db
```

### Replication Lag

**Problem**: Replica nodes are falling behind.

**Diagnosis**:
```bash
# Check replication status
curl http://localhost:8080/api/admin/cluster/replication-status

# Monitor replication lag
curl http://localhost:8080/api/admin/stats | jq '.cluster.replication_lag'
```

**Solutions**:
```toml
[clustering]
replication_factor = 2    # Reduce replication factor
consistency_level = "one"  # Allow eventual consistency

[performance]
max_parallel_workers = 4  # Increase replication workers
```

## Backup and Recovery

### Backup Failures

**Problem**: Automatic backups are failing.

**Symptoms**:
```
backup job failed
cannot write to backup destination
backup verification failed
```

**Diagnosis**:
```bash
# Check backup logs
grep "backup" /var/log/bermuda-db/bermuda.log

# Test backup manually
bermuda-db backup --output /tmp/test-backup.tar.gz
```

**Solutions**:
```bash
# Fix permissions on backup directory
sudo mkdir -p /var/backups/bermuda-db
sudo chown bermuda-db:bermuda-db /var/backups/bermuda-db
sudo chmod 755 /var/backups/bermuda-db

# Check disk space for backups
df -h /var/backups

# Update backup configuration
[backup]
destination = "/var/backups/bermuda-db"
compression_enabled = true
```

### Recovery Issues

**Problem**: Cannot restore from backup.

**Diagnosis**:
```bash
# Verify backup integrity
bermuda-db backup verify --backup-path /var/backups/bermuda-db/backup.tar.gz

# List backup contents
tar -tzf /var/backups/bermuda-db/backup.tar.gz
```

**Solutions**:
```bash
# Stop database before restore
sudo systemctl stop bermuda-db

# Clear existing data
sudo rm -rf /var/lib/bermuda-db/*

# Restore from backup
bermuda-db restore --backup-path /var/backups/bermuda-db/backup.tar.gz

# Start database
sudo systemctl start bermuda-db
```

## Monitoring and Logging

### Missing Metrics

**Problem**: Monitoring metrics are not being collected.

**Diagnosis**:
```bash
# Check metrics endpoint
curl http://localhost:8080/metrics

# Verify monitoring configuration
grep -A 10 "\[monitoring\]" /etc/bermuda-db/config.toml
```

**Solutions**:
```toml
[monitoring]
enabled = true
metrics_port = 9100
metrics_path = "/metrics"
performance_schema_enabled = true
```

### Log File Issues

**Problem**: Log files are not being written or rotated properly.

**Solutions**:
```bash
# Check log directory permissions
ls -la /var/log/bermuda-db/
sudo chown bermuda-db:bermuda-db /var/log/bermuda-db/

# Fix log configuration
[logging]
output = "file"
file = "/var/log/bermuda-db/bermuda.log"
max_size = "100MB"
max_files = 10
```

### High Log Volume

**Problem**: Logs are filling up disk space.

**Solutions**:
```toml
[logging]
level = "warn"           # Reduce log verbosity
max_size = "50MB"        # Smaller log files
max_files = 5            # Keep fewer files
compress_old_files = true

[logging.components]
network = "error"        # Reduce noisy network logs
storage = "info"         # Keep important storage logs
```

## Getting Additional Help

### Diagnostic Information Collection

When reporting issues, collect this diagnostic information:

```bash
#!/bin/bash
# Bermuda DB Diagnostic Collection Script

echo "=== System Information ==="
uname -a
cat /etc/os-release

echo "=== Service Status ==="
sudo systemctl status bermuda-db

echo "=== Configuration ==="
bermuda-db --config /etc/bermuda-db/config.toml --show-config

echo "=== Health Check ==="
curl -s http://localhost:8080/health | jq .

echo "=== Statistics ==="
curl -s http://localhost:8080/api/admin/stats | jq .

echo "=== Recent Logs ==="
tail -100 /var/log/bermuda-db/bermuda.log

echo "=== Resource Usage ==="
free -h
df -h
ps aux | grep bermuda-db
```

### Support Channels

- **Documentation**: https://docs.bermuda-db.com
- **GitHub Issues**: https://github.com/bermuda-family/bermuda-db/issues
- **Discord Community**: https://discord.gg/bermuda-db
- **Email Support**: support@bermuda-family.com

This troubleshooting guide covers the most common issues with Bermuda DB. For issues not covered here, please consult the community forums or contact support with the diagnostic information.