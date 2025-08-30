# Bermuda DB Deployment Guide

This guide covers all aspects of deploying Bermuda DB in various environments, from development to large-scale production deployments.

## Table of Contents

- [System Requirements](#system-requirements)
- [Installation Methods](#installation-methods)
- [Configuration](#configuration)
- [Development Setup](#development-setup)
- [Production Deployment](#production-deployment)
- [Container Deployment](#container-deployment)
- [Cloud Deployment](#cloud-deployment)
- [High Availability Setup](#high-availability-setup)
- [Monitoring and Logging](#monitoring-and-logging)
- [Security Configuration](#security-configuration)

## System Requirements

### Minimum Requirements
- **CPU**: 2 cores (x86_64 or ARM64)
- **RAM**: 2 GB available memory
- **Storage**: 10 GB available disk space
- **OS**: Linux (Ubuntu 18.04+), macOS (10.15+), Windows 10/11

### Recommended Production Requirements
- **CPU**: 8+ cores (x86_64 or ARM64)
- **RAM**: 16+ GB available memory
- **Storage**: 100+ GB SSD storage
- **Network**: Gigabit Ethernet
- **OS**: Linux (Ubuntu 20.04 LTS or newer)

### Supported Platforms
- **Linux**: Ubuntu, Debian, RHEL, CentOS, Fedora, SUSE, Amazon Linux
- **macOS**: Intel and Apple Silicon (M1/M2)
- **Windows**: Windows 10, Windows 11, Windows Server 2019/2022
- **FreeBSD**: 12.0 and newer
- **Docker**: Any platform supporting Docker 20.10+
- **Kubernetes**: 1.20+

## Installation Methods

### Native Package Installation

#### Windows (MSI Installer)

1. **Download the MSI installer** from the releases page
2. **Run the installer** with administrator privileges:
   ```powershell
   msiexec /i bermuda-db-setup.msi /l*v install.log
   ```
3. **Configure the service**:
   ```powershell
   # Start the service
   Start-Service BermudaDB
   
   # Enable auto-start
   Set-Service BermudaDB -StartupType Automatic
   ```
4. **Verify installation**:
   ```powershell
   # Check service status
   Get-Service BermudaDB
   
   # Test connection
   Invoke-RestMethod -Uri "http://localhost:8080/health"
   ```

#### macOS (PKG Installer)

1. **Install via PKG**:
   ```bash
   sudo installer -pkg bermuda-db.pkg -target /
   ```
2. **Or install via Homebrew**:
   ```bash
   brew tap bermuda-family/bermuda-db
   brew install bermuda-db
   ```
3. **Start the service**:
   ```bash
   # Using launchctl
   sudo launchctl load /Library/LaunchDaemons/com.bermuda-family.bermuda-db.plist
   
   # Or using brew services
   brew services start bermuda-db
   ```

#### Linux (Package Managers)

**Debian/Ubuntu (DEB)**:
```bash
# Download and install
wget https://releases.bermuda-db.com/bermuda-db_1.0.0_amd64.deb
sudo dpkg -i bermuda-db_1.0.0_amd64.deb

# Start and enable service
sudo systemctl start bermuda-db
sudo systemctl enable bermuda-db
```

**RHEL/CentOS/Fedora (RPM)**:
```bash
# Download and install
wget https://releases.bermuda-db.com/bermuda-db-1.0.0-1.x86_64.rpm
sudo rpm -i bermuda-db-1.0.0-1.x86_64.rpm

# Start and enable service
sudo systemctl start bermuda-db
sudo systemctl enable bermuda-db
```

**Arch Linux (AUR)**:
```bash
# Using yay
yay -S bermuda-db

# Using paru
paru -S bermuda-db
```

### Portable Executables

For systems without package managers or for portable installations:

1. **Download the portable archive** for your platform
2. **Extract and run**:
   ```bash
   # Linux/macOS
   tar -xzf bermuda-db-portable-linux-x64.tar.gz
   cd bermuda-db-portable
   ./start.sh
   
   # Windows
   # Extract bermuda-db-portable-windows-x64.zip
   # Run start.bat
   ```

### Source Installation

For advanced users or custom builds:

```bash
# Clone repository
git clone https://github.com/bermuda-family/bermuda-db.git
cd bermuda-db

# Build with Rust
cargo build --release

# Install
sudo cargo install --path . --root /usr/local
```

## Configuration

### Configuration File Location

- **Linux**: `/etc/bermuda-db/config.toml`
- **macOS**: `/usr/local/etc/bermuda-db/config.toml`
- **Windows**: `C:\ProgramData\BermudaDB\config.toml`
- **Portable**: `./config/config.toml`

### Basic Configuration

```toml
[server]
# Network binding
bind_address = "0.0.0.0"
port = 8080
websocket_port = 8081

# Security
tls_enabled = false
tls_cert_path = "/etc/ssl/certs/bermuda-db.crt"
tls_key_path = "/etc/ssl/private/bermuda-db.key"

[storage]
# Data directory
data_dir = "/var/lib/bermuda-db"
# Maximum memory usage for buffer pool
max_memory = "8GB"
# Page size (4KB, 8KB, 16KB, 32KB)
page_size = "4KB"
# Compression algorithm (none, lz4, zstd)
compression = "lz4"

[performance]
# Worker thread count (0 = auto)
worker_threads = 0
# Query timeout in seconds
query_timeout = 300
# Connection pool size
max_connections = 1000

[logging]
level = "info"
file = "/var/log/bermuda-db/bermuda.log"
max_size = "100MB"
max_files = 10

[backup]
enabled = true
schedule = "0 2 * * *"  # Daily at 2 AM
retention_days = 30
destination = "/var/backups/bermuda-db"

[clustering]
enabled = false
node_id = "node1"
cluster_nodes = [
  "bermuda1.example.com:8080",
  "bermuda2.example.com:8080",
  "bermuda3.example.com:8080"
]
```

## Development Setup

### Quick Development Start

1. **Install Bermuda DB**:
   ```bash
   # Using package manager
   brew install bermuda-db  # macOS
   sudo apt install bermuda-db  # Ubuntu
   ```

2. **Create development config**:
   ```bash
   mkdir -p ~/.config/bermuda-db
   cat > ~/.config/bermuda-db/config.toml << EOF
   [server]
   bind_address = "127.0.0.1"
   port = 8080
   
   [storage]
   data_dir = "./dev-data"
   max_memory = "2GB"
   
   [logging]
   level = "debug"
   file = "./dev.log"
   EOF
   ```

3. **Start development server**:
   ```bash
   bermuda-db --config ~/.config/bermuda-db/config.toml
   ```

### Development with Docker

```bash
# Quick development setup
docker run -d \
  --name bermuda-dev \
  -p 8080:8080 \
  -v $(pwd)/dev-data:/data \
  -e BERMUDA_LOG_LEVEL=debug \
  bermuda-family/bermuda-db:latest

# With custom config
docker run -d \
  --name bermuda-dev \
  -p 8080:8080 \
  -v $(pwd)/config.toml:/etc/bermuda-db/config.toml \
  -v $(pwd)/dev-data:/var/lib/bermuda-db \
  bermuda-family/bermuda-db:latest
```

## Production Deployment

### Single Node Production Setup

1. **System Preparation**:
   ```bash
   # Create dedicated user
   sudo useradd -r -s /bin/false bermuda-db
   
   # Create directories
   sudo mkdir -p /var/lib/bermuda-db
   sudo mkdir -p /var/log/bermuda-db
   sudo mkdir -p /etc/bermuda-db
   
   # Set permissions
   sudo chown bermuda-db:bermuda-db /var/lib/bermuda-db
   sudo chown bermuda-db:bermuda-db /var/log/bermuda-db
   ```

2. **Production Configuration**:
   ```toml
   [server]
   bind_address = "0.0.0.0"
   port = 8080
   tls_enabled = true
   tls_cert_path = "/etc/ssl/certs/bermuda-db.crt"
   tls_key_path = "/etc/ssl/private/bermuda-db.key"
   
   [storage]
   data_dir = "/var/lib/bermuda-db"
   max_memory = "12GB"  # 75% of available RAM
   compression = "lz4"
   
   [performance]
   worker_threads = 8
   max_connections = 2000
   query_timeout = 300
   
   [security]
   jwt_secret = "your-super-secure-secret-key-here"
   password_hash_rounds = 12
   session_timeout = 3600
   
   [backup]
   enabled = true
   schedule = "0 2 * * *"
   retention_days = 30
   destination = "s3://your-backup-bucket/bermuda-db/"
   ```

3. **SSL Certificate Setup**:
   ```bash
   # Using Let's Encrypt
   sudo certbot certonly --standalone -d your-domain.com
   
   # Copy certificates
   sudo cp /etc/letsencrypt/live/your-domain.com/fullchain.pem /etc/ssl/certs/bermuda-db.crt
   sudo cp /etc/letsencrypt/live/your-domain.com/privkey.pem /etc/ssl/private/bermuda-db.key
   sudo chown bermuda-db:bermuda-db /etc/ssl/certs/bermuda-db.crt
   sudo chown bermuda-db:bermuda-db /etc/ssl/private/bermuda-db.key
   sudo chmod 600 /etc/ssl/private/bermuda-db.key
   ```

4. **Firewall Configuration**:
   ```bash
   # UFW (Ubuntu)
   sudo ufw allow 8080/tcp
   sudo ufw allow 22/tcp  # SSH
   sudo ufw enable
   
   # FirewallD (RHEL/CentOS)
   sudo firewall-cmd --permanent --add-port=8080/tcp
   sudo firewall-cmd --reload
   ```

5. **Start Production Service**:
   ```bash
   sudo systemctl start bermuda-db
   sudo systemctl enable bermuda-db
   sudo systemctl status bermuda-db
   ```

### Load Balancer Setup

**Nginx Configuration** (`/etc/nginx/sites-available/bermuda-db`):
```nginx
upstream bermuda_backend {
    least_conn;
    server bermuda1.example.com:8080 max_fails=3 fail_timeout=30s;
    server bermuda2.example.com:8080 max_fails=3 fail_timeout=30s;
    server bermuda3.example.com:8080 max_fails=3 fail_timeout=30s;
}

server {
    listen 80;
    listen 443 ssl http2;
    server_name bermuda-db.example.com;
    
    # SSL configuration
    ssl_certificate /etc/ssl/certs/bermuda-db.crt;
    ssl_certificate_key /etc/ssl/private/bermuda-db.key;
    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers HIGH:!aNULL:!MD5;
    
    # Redirect HTTP to HTTPS
    if ($scheme != "https") {
        return 301 https://$host$request_uri;
    }
    
    location / {
        proxy_pass http://bermuda_backend;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        
        # WebSocket support
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        
        # Timeouts
        proxy_connect_timeout 60s;
        proxy_send_timeout 60s;
        proxy_read_timeout 60s;
    }
    
    # Health check endpoint
    location /health {
        access_log off;
        proxy_pass http://bermuda_backend;
        proxy_set_header Host $host;
    }
}
```

## Container Deployment

### Docker Deployment

**Basic Docker Run**:
```bash
docker run -d \
  --name bermuda-db \
  --restart unless-stopped \
  -p 8080:8080 \
  -v bermuda-data:/var/lib/bermuda-db \
  -v bermuda-logs:/var/log/bermuda-db \
  -v $(pwd)/config.toml:/etc/bermuda-db/config.toml \
  --user 1000:1000 \
  bermuda-family/bermuda-db:latest
```

**Production Docker Compose** (`docker-compose.prod.yml`):
```yaml
version: '3.8'

services:
  bermuda-db:
    image: bermuda-family/bermuda-db:latest
    container_name: bermuda-db
    restart: unless-stopped
    ports:
      - "8080:8080"
    volumes:
      - bermuda-data:/var/lib/bermuda-db
      - bermuda-logs:/var/log/bermuda-db
      - ./config/production.toml:/etc/bermuda-db/config.toml:ro
      - ./ssl:/etc/ssl/bermuda-db:ro
    environment:
      - BERMUDA_CONFIG_FILE=/etc/bermuda-db/config.toml
      - RUST_LOG=info
    user: "1000:1000"
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/health"]
      interval: 30s
      timeout: 10s
      retries: 3
    deploy:
      resources:
        limits:
          memory: 16G
          cpus: '8'
        reservations:
          memory: 8G
          cpus: '4'

  nginx:
    image: nginx:alpine
    container_name: bermuda-nginx
    restart: unless-stopped
    ports:
      - "80:80"
      - "443:443"
    volumes:
      - ./nginx/nginx.conf:/etc/nginx/nginx.conf:ro
      - ./ssl:/etc/ssl/nginx:ro
    depends_on:
      - bermuda-db

  prometheus:
    image: prom/prometheus:latest
    container_name: bermuda-prometheus
    restart: unless-stopped
    ports:
      - "9090:9090"
    volumes:
      - ./monitoring/prometheus.yml:/etc/prometheus/prometheus.yml:ro
      - prometheus-data:/prometheus

  grafana:
    image: grafana/grafana:latest
    container_name: bermuda-grafana
    restart: unless-stopped
    ports:
      - "3000:3000"
    volumes:
      - grafana-data:/var/lib/grafana
      - ./monitoring/grafana-dashboards:/etc/grafana/provisioning/dashboards:ro
    environment:
      - GF_SECURITY_ADMIN_PASSWORD=secure-password-here

volumes:
  bermuda-data:
  bermuda-logs:
  prometheus-data:
  grafana-data:
```

### Kubernetes Deployment

**Namespace and ConfigMap** (`k8s/namespace.yaml`):
```yaml
apiVersion: v1
kind: Namespace
metadata:
  name: bermuda-db
---
apiVersion: v1
kind: ConfigMap
metadata:
  name: bermuda-config
  namespace: bermuda-db
data:
  config.toml: |
    [server]
    bind_address = "0.0.0.0"
    port = 8080
    
    [storage]
    data_dir = "/var/lib/bermuda-db"
    max_memory = "12GB"
    compression = "lz4"
    
    [performance]
    worker_threads = 8
    max_connections = 2000
    
    [logging]
    level = "info"
    file = "/var/log/bermuda-db/bermuda.log"
```

**Deployment** (`k8s/deployment.yaml`):
```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: bermuda-db
  namespace: bermuda-db
  labels:
    app: bermuda-db
spec:
  replicas: 3
  selector:
    matchLabels:
      app: bermuda-db
  template:
    metadata:
      labels:
        app: bermuda-db
    spec:
      containers:
      - name: bermuda-db
        image: bermuda-family/bermuda-db:latest
        ports:
        - containerPort: 8080
          name: http
        volumeMounts:
        - name: data
          mountPath: /var/lib/bermuda-db
        - name: config
          mountPath: /etc/bermuda-db
        - name: logs
          mountPath: /var/log/bermuda-db
        env:
        - name: BERMUDA_CONFIG_FILE
          value: "/etc/bermuda-db/config.toml"
        resources:
          requests:
            memory: "8Gi"
            cpu: "4"
          limits:
            memory: "16Gi"
            cpu: "8"
        livenessProbe:
          httpGet:
            path: /health
            port: 8080
          initialDelaySeconds: 30
          periodSeconds: 10
        readinessProbe:
          httpGet:
            path: /health
            port: 8080
          initialDelaySeconds: 5
          periodSeconds: 5
      volumes:
      - name: config
        configMap:
          name: bermuda-config
      - name: logs
        emptyDir: {}
      - name: data
        persistentVolumeClaim:
          claimName: bermuda-data
```

**Persistent Volume Claim** (`k8s/pvc.yaml`):
```yaml
apiVersion: v1
kind: PersistentVolumeClaim
metadata:
  name: bermuda-data
  namespace: bermuda-db
spec:
  accessModes:
    - ReadWriteOnce
  storageClassName: fast-ssd
  resources:
    requests:
      storage: 1Ti
```

**Service and Ingress** (`k8s/service.yaml`):
```yaml
apiVersion: v1
kind: Service
metadata:
  name: bermuda-db-service
  namespace: bermuda-db
spec:
  selector:
    app: bermuda-db
  ports:
  - name: http
    port: 8080
    targetPort: 8080
  type: ClusterIP
---
apiVersion: networking.k8s.io/v1
kind: Ingress
metadata:
  name: bermuda-db-ingress
  namespace: bermuda-db
  annotations:
    kubernetes.io/ingress.class: nginx
    cert-manager.io/cluster-issuer: letsencrypt-prod
    nginx.ingress.kubernetes.io/proxy-connect-timeout: "300"
    nginx.ingress.kubernetes.io/proxy-read-timeout: "300"
    nginx.ingress.kubernetes.io/proxy-send-timeout: "300"
spec:
  tls:
  - hosts:
    - bermuda-db.example.com
    secretName: bermuda-db-tls
  rules:
  - host: bermuda-db.example.com
    http:
      paths:
      - path: /
        pathType: Prefix
        backend:
          service:
            name: bermuda-db-service
            port:
              number: 8080
```

**Deploy to Kubernetes**:
```bash
# Apply all configurations
kubectl apply -f k8s/

# Check deployment status
kubectl get pods -n bermuda-db
kubectl get svc -n bermuda-db
kubectl get ingress -n bermuda-db

# View logs
kubectl logs -f deployment/bermuda-db -n bermuda-db
```

## Cloud Deployment

### AWS Deployment

**ECS Task Definition**:
```json
{
  "family": "bermuda-db",
  "networkMode": "awsvpc",
  "requiresCompatibilities": ["FARGATE"],
  "cpu": "4096",
  "memory": "16384",
  "executionRoleArn": "arn:aws:iam::account:role/ecsTaskExecutionRole",
  "taskRoleArn": "arn:aws:iam::account:role/bermuda-db-task-role",
  "containerDefinitions": [
    {
      "name": "bermuda-db",
      "image": "bermuda-family/bermuda-db:latest",
      "portMappings": [
        {
          "containerPort": 8080,
          "protocol": "tcp"
        }
      ],
      "environment": [
        {
          "name": "BERMUDA_CONFIG_FILE",
          "value": "/etc/bermuda-db/config.toml"
        }
      ],
      "mountPoints": [
        {
          "sourceVolume": "bermuda-data",
          "containerPath": "/var/lib/bermuda-db"
        }
      ],
      "logConfiguration": {
        "logDriver": "awslogs",
        "options": {
          "awslogs-group": "/ecs/bermuda-db",
          "awslogs-region": "us-west-2",
          "awslogs-stream-prefix": "ecs"
        }
      }
    }
  ],
  "volumes": [
    {
      "name": "bermuda-data",
      "efsVolumeConfiguration": {
        "fileSystemId": "fs-1234567890abcdef0"
      }
    }
  ]
}
```

### Azure Container Instances

```bash
az container create \
  --resource-group bermuda-rg \
  --name bermuda-db \
  --image bermuda-family/bermuda-db:latest \
  --cpu 4 \
  --memory 16 \
  --ip-address Public \
  --ports 8080 \
  --environment-variables \
    BERMUDA_CONFIG_FILE=/etc/bermuda-db/config.toml \
  --azure-file-volume-share-name bermuda-data \
  --azure-file-volume-account-name storageaccount \
  --azure-file-volume-account-key $(az storage account keys list --resource-group bermuda-rg --account-name storageaccount --query "[0].value" -o tsv) \
  --azure-file-volume-mount-path /var/lib/bermuda-db
```

### Google Cloud Run

```bash
# Deploy to Cloud Run
gcloud run deploy bermuda-db \
  --image bermuda-family/bermuda-db:latest \
  --platform managed \
  --region us-central1 \
  --allow-unauthenticated \
  --memory 16Gi \
  --cpu 4 \
  --max-instances 10 \
  --set-env-vars BERMUDA_CONFIG_FILE=/etc/bermuda-db/config.toml
```

## High Availability Setup

### Multi-Node Cluster

**Node 1 Configuration** (`/etc/bermuda-db/node1.toml`):
```toml
[server]
bind_address = "0.0.0.0"
port = 8080

[clustering]
enabled = true
node_id = "node1"
bind_address = "10.0.1.10"
cluster_port = 8090
join_nodes = ["10.0.1.11:8090", "10.0.1.12:8090"]

[storage]
data_dir = "/var/lib/bermuda-db"
replication_factor = 3
consistency_level = "quorum"

[monitoring]
enabled = true
metrics_port = 9100
```

**Keepalived Configuration** (for VIP):
```bash
# /etc/keepalived/keepalived.conf
vrrp_instance VI_1 {
    state MASTER
    interface eth0
    virtual_router_id 51
    priority 110
    advert_int 1
    authentication {
        auth_type PASS
        auth_pass secret
    }
    virtual_ipaddress {
        10.0.1.100
    }
}
```

### Backup and Recovery

**Automated Backup Script** (`/usr/local/bin/backup-bermuda.sh`):
```bash
#!/bin/bash
set -euo pipefail

BACKUP_DIR="/var/backups/bermuda-db"
S3_BUCKET="s3://your-backup-bucket/bermuda-db"
DATE=$(date +%Y%m%d_%H%M%S)
RETENTION_DAYS=30

# Create backup
bermuda-db backup \
  --output "${BACKUP_DIR}/backup_${DATE}.tar.gz" \
  --compress \
  --verify

# Upload to S3
aws s3 cp "${BACKUP_DIR}/backup_${DATE}.tar.gz" \
  "${S3_BUCKET}/backup_${DATE}.tar.gz" \
  --storage-class STANDARD_IA

# Cleanup old backups
find "${BACKUP_DIR}" -name "backup_*.tar.gz" \
  -mtime +${RETENTION_DAYS} -delete

# Cleanup old S3 backups
aws s3 ls "${S3_BUCKET}/" --recursive \
  | awk '$1 <= "'$(date -d "-${RETENTION_DAYS} days" +%Y-%m-%d)'" {print $4}' \
  | xargs -I {} aws s3 rm "${S3_BUCKET}/{}"
```

**Cron Schedule** (`/etc/cron.d/bermuda-backup`):
```bash
# Daily backup at 2 AM
0 2 * * * bermuda-db /usr/local/bin/backup-bermuda.sh
```

This comprehensive deployment guide covers all major deployment scenarios for Bermuda DB. For specific questions or advanced configurations, consult the other documentation files or contact support.