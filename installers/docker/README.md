# Bermuda DB Docker Deployment

This directory contains comprehensive Docker and Kubernetes deployment configurations for Bermuda DB.

## Quick Start

### Docker Run (Development)

```bash
# Run with default settings
docker run -d --name bermuda-db -p 27017:27017 -p 8080:8080 bermuda-family/bermuda-db:latest

# Run with persistent storage
docker run -d --name bermuda-db \
  -p 27017:27017 -p 8080:8080 \
  -v bermuda-data:/app/data \
  -v bermuda-logs:/app/logs \
  bermuda-family/bermuda-db:latest

# Run with custom configuration
docker run -d --name bermuda-db \
  -p 27017:27017 -p 8080:8080 \
  -v $(pwd)/config/bermuda-db.toml:/app/config/bermuda-db.toml \
  -v bermuda-data:/app/data \
  bermuda-family/bermuda-db:latest
```

### Docker Compose (Recommended)

```bash
# Production deployment
docker-compose up -d

# Development with hot reload
docker-compose -f docker-compose.dev.yml up

# With monitoring stack
docker-compose --profile monitoring up -d

# With reverse proxy
docker-compose --profile with-proxy up -d
```

### Kubernetes Deployment

```bash
# Deploy to Kubernetes
./k8s/deploy.sh

# Dry run first
./k8s/deploy.sh bermuda-db production true

# Custom namespace
./k8s/deploy.sh my-bermuda-db production
```

## Images Available

### Production Image: `bermuda-family/bermuda-db:latest`
- **Size**: ~50MB (Alpine-based)
- **Architecture**: Multi-arch (x86_64, ARM64)
- **Features**: Optimized for production, minimal attack surface
- **User**: Non-root (bermuda:1000)

### Development Image: `bermuda-family/bermuda-db:dev`
- **Size**: ~500MB (includes dev tools)
- **Features**: Hot reload, debugging tools, verbose logging
- **Use Case**: Local development and testing

## Configuration

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `BERMUDA_LOG_LEVEL` | `info` | Log level (debug, info, warn, error) |
| `BERMUDA_JWT_SECRET` | `default-secret` | JWT signing secret |
| `BERMUDA_DB_DATA` | `/app/data` | Data directory path |
| `BERMUDA_DB_CONFIG` | `/app/config/bermuda-db.toml` | Configuration file path |
| `TZ` | `UTC` | Timezone setting |

### Volumes

| Path | Purpose | Recommended Size |
|------|---------|------------------|
| `/app/data` | Database files | 100GB+ |
| `/app/logs` | Log files | 20GB |
| `/app/backup` | Backup files | 500GB |

### Ports

| Port | Service | Protocol |
|------|---------|----------|
| 27017 | Database | TCP |
| 8080 | Web UI/API | HTTP |
| 27018 | Clustering | TCP |

## Docker Compose Profiles

### Default
- Bermuda DB server
- Basic configuration

### `monitoring`
- Prometheus metrics collection
- Grafana dashboards
- Alerting rules

### `with-proxy`
- Nginx reverse proxy
- SSL termination
- Load balancing

### `with-cache`
- Redis cache integration
- Performance optimization

## Kubernetes Features

### High Availability
- 3 replica deployment
- Pod anti-affinity rules
- Rolling updates
- Health checks

### Security
- Non-root containers
- Network policies
- RBAC configuration
- Secret management

### Monitoring
- Prometheus integration
- Grafana dashboards
- Custom alerting rules
- ServiceMonitor/PodMonitor

### Storage
- Persistent volumes
- Backup integration
- Storage classes

## Health Checks

### Container Health
```bash
# Docker health check
docker exec bermuda-db bermuda-db --health-check

# HTTP health check
curl http://localhost:8080/health
```

### Kubernetes Health
```bash
# Pod readiness
kubectl get pods -l app.kubernetes.io/name=bermuda-db

# Service health
kubectl port-forward service/bermuda-db 8080:8080
curl http://localhost:8080/health
```

## Monitoring

### Metrics Endpoint
- **URL**: `http://localhost:8080/metrics`
- **Format**: Prometheus format
- **Metrics**: Performance, connections, storage, clustering

### Grafana Dashboard
- Pre-built dashboard included
- Real-time monitoring
- Alerting integration

### Key Metrics
- `bermuda_db_active_connections`
- `bermuda_db_queries_total`
- `bermuda_db_memory_usage_bytes`
- `bermuda_db_storage_size_bytes`

## Clustering

### Docker Swarm
```bash
# Create swarm service
docker service create \
  --name bermuda-db \
  --replicas 3 \
  --network bermuda-network \
  -p 27017:27017 \
  bermuda-family/bermuda-db:latest
```

### Kubernetes Clustering
- StatefulSet for ordered deployment
- Headless service for discovery
- Persistent volume per pod
- Automatic failover

## Security Best Practices

### Production Security
1. **Change default secrets**
   ```bash
   export BERMUDA_JWT_SECRET="your-secure-secret-here"
   ```

2. **Enable authentication**
   ```toml
   [security]
   enable_auth = true
   ```

3. **Use TLS certificates**
   ```bash
   kubectl create secret tls bermuda-db-tls --cert=cert.pem --key=key.pem
   ```

4. **Network policies**
   - Restrict ingress/egress
   - Namespace isolation
   - Service-to-service communication

### Container Security
- Non-root user execution
- Read-only root filesystem (where possible)
- Dropped capabilities
- Security contexts

## Troubleshooting

### Common Issues

1. **Container won't start**
   ```bash
   # Check logs
   docker logs bermuda-db
   
   # Check configuration
   docker exec bermuda-db cat /app/config/bermuda-db.toml
   ```

2. **Connection refused**
   ```bash
   # Check port binding
   docker port bermuda-db
   
   # Check firewall
   telnet localhost 27017
   ```

3. **Permission errors**
   ```bash
   # Check volume permissions
   docker exec bermuda-db ls -la /app/data
   
   # Fix permissions
   docker exec --user root bermuda-db chown -R 1000:1000 /app/data
   ```

### Kubernetes Troubleshooting

1. **Pods not ready**
   ```bash
   kubectl describe pod -l app.kubernetes.io/name=bermuda-db
   kubectl logs -l app.kubernetes.io/name=bermuda-db
   ```

2. **Service not accessible**
   ```bash
   kubectl get endpoints bermuda-db
   kubectl port-forward service/bermuda-db 27017:27017
   ```

3. **Storage issues**
   ```bash
   kubectl get pvc
   kubectl describe pvc bermuda-db-data
   ```

## Performance Tuning

### Resource Limits
```yaml
resources:
  requests:
    cpu: 500m
    memory: 1Gi
  limits:
    cpu: 2
    memory: 4Gi
```

### Storage Optimization
- Use SSD storage classes
- Enable compression
- Configure appropriate cache sizes

### Network Optimization
- Use host networking for high throughput
- Configure connection pooling
- Optimize buffer sizes

## Backup and Recovery

### Docker Backup
```bash
# Create backup
docker exec bermuda-db bermuda-admin backup --output /app/backup/backup.tar.gz

# Copy backup out
docker cp bermuda-db:/app/backup/backup.tar.gz ./backup.tar.gz
```

### Kubernetes Backup
```bash
# Create backup job
kubectl create job backup-$(date +%Y%m%d) --from=cronjob/bermuda-db-backup
```

## Updates and Migrations

### Rolling Updates
```bash
# Docker Compose
docker-compose pull
docker-compose up -d

# Kubernetes
kubectl set image deployment/bermuda-db bermuda-db=bermuda-family/bermuda-db:new-version
```

### Migration Scripts
- Included in container
- Automatic schema updates
- Data format migrations

## Support

### Documentation
- Configuration reference: `/app/docs/`
- API documentation: `http://localhost:8080/docs`
- BQL language guide: `http://localhost:8080/bql-docs`

### Logs
```bash
# Container logs
docker logs -f bermuda-db

# Kubernetes logs
kubectl logs -f -l app.kubernetes.io/name=bermuda-db
```

### Debug Mode
```bash
# Enable debug logging
docker run -e BERMUDA_LOG_LEVEL=debug bermuda-family/bermuda-db:latest
```

## Building Custom Images

### Custom Configuration
```dockerfile
FROM bermuda-family/bermuda-db:latest
COPY my-config.toml /app/config/bermuda-db.toml
```

### With Extensions
```dockerfile
FROM bermuda-family/bermuda-db:latest
COPY extensions/ /app/extensions/
```

### Multi-stage Build
```dockerfile
FROM bermuda-family/bermuda-db:dev AS builder
COPY src/ /app/src/
RUN cargo build --release

FROM bermuda-family/bermuda-db:latest
COPY --from=builder /app/target/release/my-extension /app/bin/
```

---

For more information, visit the [Bermuda DB Documentation](https://bermuda-db.com/docs).