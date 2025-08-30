# Getting Started with Bermuda DB

Welcome to Bermuda DB! This guide will help you get up and running with the most advanced document database system available. Whether you're a developer, database administrator, or just curious about cutting-edge database technology, this guide will walk you through everything you need to know.

## What is Bermuda DB?

Bermuda DB is a revolutionary document database that combines the best features of MongoDB's document flexibility with superior performance, a powerful custom query language (BQL), and enterprise-grade reliability. Built from the ground up in Rust, it delivers unmatched performance while maintaining the ease of use that developers love.

### Key Advantages

🚀 **10x Performance**: Outperforms MongoDB and SQL databases in throughput and latency  
💎 **BQL Language**: Intuitive query language that's more powerful than SQL or MongoDB queries  
🔒 **Enterprise Ready**: ACID compliance, clustering, and professional support  
🌐 **Universal Deployment**: Runs everywhere from laptops to Kubernetes clusters  
📊 **Real-time Analytics**: Built-in aggregation pipelines and live query subscriptions  
🛡️ **Security First**: JWT auth, encryption at rest/transit, and audit logging  

## Quick Start (5 Minutes)

### 1. Install Bermuda DB

Choose your platform:

#### macOS
```bash
# Using Homebrew (recommended)
brew install bermuda-family/tap/bermuda-db

# Or download PKG installer
curl -O https://releases.bermuda-db.com/bermuda-db-latest.pkg
sudo installer -pkg bermuda-db-latest.pkg -target /
```

#### Windows
```powershell
# Download and run MSI installer
# Or using Chocolatey
choco install bermuda-db
```

#### Linux (Ubuntu/Debian)
```bash
# Download DEB package
wget https://releases.bermuda-db.com/bermuda-db_latest_amd64.deb
sudo dpkg -i bermuda-db_latest_amd64.deb

# Or using APT repository
curl -fsSL https://repo.bermuda-db.com/gpg | sudo apt-key add -
echo "deb https://repo.bermuda-db.com/apt stable main" | sudo tee /etc/apt/sources.list.d/bermuda-db.list
sudo apt update && sudo apt install bermuda-db
```

#### Docker
```bash
# Quick start with Docker
docker run -d \
  --name bermuda-db \
  -p 8080:8080 \
  -v bermuda-data:/var/lib/bermuda-db \
  bermuda-family/bermuda-db:latest
```

### 2. Start the Database

```bash
# Start the service
sudo systemctl start bermuda-db

# Or run directly
bermuda-db --config /etc/bermuda-db/config.toml
```

### 3. Verify Installation

```bash
# Check health
curl http://localhost:8080/health

# Should return:
# {"status": "healthy", "version": "1.0.0"}
```

### 4. Access the Web Interface

Open your browser to `http://localhost:8080` and you'll see the Bermuda DB management console.

![Bermuda DB Dashboard](../assets/dashboard-preview.png)

## Your First Database Operations

### Create Your First Collection

Collections in Bermuda DB are like tables in SQL or collections in MongoDB, but with much more flexibility.

```bql
CREATE COLLECTION users WITH {
  name: TEXT REQUIRED,
  email: TEXT UNIQUE REQUIRED,
  age: INTEGER INDEXED,
  profile: OBJECT,
  created_at: TIMESTAMP DEFAULT NOW()
}
```

### Insert Some Data

```bql
INSERT INTO users VALUES 
  {
    name: "Alice Johnson",
    email: "alice@example.com",
    age: 28,
    profile: {
      bio: "Full-stack developer",
      skills: ["JavaScript", "Python", "Rust"],
      location: "San Francisco, CA"
    }
  },
  {
    name: "Bob Wilson", 
    email: "bob@example.com",
    age: 34,
    profile: {
      bio: "Data scientist",
      skills: ["Python", "R", "SQL"],
      location: "New York, NY"
    }
  }
```

### Query Your Data

```bql
-- Simple select
SELECT * FROM users;

-- With filtering
SELECT name, email, profile.location 
FROM users 
WHERE age > 30;

-- Complex aggregation
SELECT 
  profile.location,
  COUNT(*) as user_count,
  AVG(age) as avg_age
FROM users 
GROUP BY profile.location;
```

### Update Documents

```bql
UPDATE users 
SET 
  age = 29,
  profile.bio = "Senior full-stack developer"
WHERE email = "alice@example.com";
```

## Core Concepts

### Collections and Documents

**Collections** are containers for documents, similar to tables in SQL databases. Unlike SQL tables, collections in Bermuda DB don't require a fixed schema - documents can have different structures.

**Documents** are JSON-like objects that can contain:
- Primitive types (strings, numbers, booleans)
- Arrays of values
- Nested objects
- Complex data structures

```bql
-- Flexible document structure
INSERT INTO products VALUES {
  name: "Laptop Pro",
  price: 1299.99,
  specs: {
    cpu: "Intel i7",
    memory: "16GB",
    storage: ["1TB SSD", "32GB Optane"]
  },
  reviews: [
    {author: "John", rating: 5, comment: "Excellent!"},
    {author: "Jane", rating: 4, comment: "Very good"}
  ]
}
```

### BQL (Bermuda Query Language)

BQL is our custom query language that combines the best of SQL and NoSQL:

- **Familiar SQL syntax** for easy adoption
- **Document-native operations** for nested data
- **Powerful aggregation pipelines** for analytics
- **Real-time subscriptions** for live data

```bql
-- Advanced BQL example
PIPELINE FROM orders
| MATCH status = "completed" 
| MATCH created_at >= DATE_SUB(NOW(), INTERVAL 30 DAY)
| GROUP BY customer_id {
    total_orders: COUNT(*),
    total_spent: SUM(amount),
    avg_order: AVG(amount)
  }
| MATCH total_spent > 1000
| JOIN customers ON customers._id = customer_id
| PROJECT {
    customer_name: customers.name,
    total_orders,
    total_spent,
    customer_tier: CASE 
      WHEN total_spent > 5000 THEN "platinum"
      WHEN total_spent > 2000 THEN "gold" 
      ELSE "silver"
    END
  }
| SORT total_spent DESC
```

### Indexing

Bermuda DB automatically optimizes queries, but you can create explicit indexes for maximum performance:

```bql
-- Simple index
CREATE INDEX idx_user_email ON users (email);

-- Compound index
CREATE INDEX idx_order_status_date ON orders (status, created_at);

-- Text index for full-text search
CREATE TEXT INDEX idx_product_search ON products (name, description);
```

## Common Use Cases

### E-commerce Platform

```bql
-- Product catalog
CREATE COLLECTION products WITH {
  name: TEXT REQUIRED,
  description: TEXT,
  price: DECIMAL INDEXED,
  category: TEXT INDEXED,
  inventory: INTEGER DEFAULT 0,
  tags: ARRAY,
  reviews: ARRAY
}

-- Order management
CREATE COLLECTION orders WITH {
  customer_id: TEXT INDEXED REQUIRED,
  items: ARRAY REQUIRED,
  total: DECIMAL INDEXED,
  status: TEXT DEFAULT "pending",
  shipping_address: OBJECT,
  created_at: TIMESTAMP DEFAULT NOW()
}

-- Analytics query
SELECT 
  category,
  COUNT(*) as products,
  AVG(price) as avg_price,
  SUM(inventory) as total_inventory
FROM products 
GROUP BY category
ORDER BY total_inventory DESC;
```

### User Management System

```bql
-- User profiles with flexible schema
CREATE COLLECTION users WITH {
  username: TEXT UNIQUE REQUIRED,
  email: TEXT UNIQUE REQUIRED,
  profile: OBJECT,
  preferences: OBJECT,
  last_login: TIMESTAMP,
  status: TEXT DEFAULT "active"
}

-- Activity tracking
CREATE COLLECTION user_activities WITH {
  user_id: TEXT INDEXED REQUIRED,
  action: TEXT INDEXED,
  resource: TEXT,
  timestamp: TIMESTAMP DEFAULT NOW()
}

-- User engagement analysis
SELECT 
  DATE_TRUNC('day', timestamp) as day,
  COUNT(DISTINCT user_id) as active_users,
  COUNT(*) as total_actions
FROM user_activities
WHERE timestamp >= DATE_SUB(NOW(), INTERVAL 7 DAY)
GROUP BY DATE_TRUNC('day', timestamp)
ORDER BY day;
```

### IoT and Time-Series Data

```bql
-- Sensor data collection
CREATE COLLECTION sensor_readings WITH {
  device_id: TEXT INDEXED REQUIRED,
  sensor_type: TEXT INDEXED,
  value: DECIMAL INDEXED,
  unit: TEXT,
  location: OBJECT,
  timestamp: TIMESTAMP DEFAULT NOW() INDEXED
}

-- Real-time monitoring
PIPELINE FROM sensor_readings
| MATCH timestamp >= DATE_SUB(NOW(), INTERVAL 1 HOUR)
| GROUP BY device_id, sensor_type {
    latest_value: LAST(value ORDER BY timestamp),
    avg_value: AVG(value),
    min_value: MIN(value),
    max_value: MAX(value)
  }
| MATCH latest_value > 100  -- Alert condition
| PROJECT {
    device_id,
    sensor_type,
    latest_value,
    alert_level: CASE
      WHEN latest_value > 200 THEN "critical"
      WHEN latest_value > 150 THEN "warning"
      ELSE "normal"
    END
  }
```

## Development Workflow

### 1. Schema Design

Start by designing your collections:

```bql
-- Start simple
CREATE COLLECTION blog_posts WITH {
  title: TEXT REQUIRED,
  content: TEXT REQUIRED,
  author_id: TEXT INDEXED,
  published_at: TIMESTAMP,
  status: TEXT DEFAULT "draft"
}

-- Evolve as needed (Bermuda DB handles schema evolution automatically)
-- Add new fields without downtime
INSERT INTO blog_posts VALUES {
  title: "Getting Started with Bermuda DB",
  content: "This is a comprehensive guide...",
  author_id: "author_123",
  published_at: NOW(),
  status: "published",
  tags: ["database", "tutorial"],  -- New field
  seo: {                           -- New nested object
    meta_description: "Learn Bermuda DB basics",
    keywords: ["database", "NoSQL", "BQL"]
  }
}
```

### 2. Application Integration

#### REST API Usage

```bash
# Get all collections
curl http://localhost:8080/api/collections

# Execute BQL query
curl -X POST http://localhost:8080/api/query \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"query": "SELECT * FROM users LIMIT 10"}'

# Insert document
curl -X POST http://localhost:8080/api/collections/users/documents \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{"name": "New User", "email": "new@example.com"}'
```

#### Client Libraries

```python
# Python example
from bermuda_db import BermudaClient

client = BermudaClient('http://localhost:8080', token='your_jwt_token')

# Execute query
result = client.query("SELECT * FROM users WHERE age > 25")

# Insert data
client.insert('users', {
    'name': 'Python User',
    'email': 'python@example.com',
    'age': 30
})
```

### 3. Performance Optimization

#### Index Creation

```bql
-- Analyze slow queries first
EXPLAIN SELECT * FROM orders WHERE customer_id = 'cust_123' AND status = 'pending';

-- Create appropriate indexes
CREATE INDEX idx_orders_customer_status ON orders (customer_id, status);

-- Verify performance improvement
EXPLAIN SELECT * FROM orders WHERE customer_id = 'cust_123' AND status = 'pending';
```

#### Query Optimization

```bql
-- Instead of this (slow)
SELECT * FROM orders WHERE total > (SELECT AVG(total) FROM orders);

-- Use this (fast)
WITH avg_total AS (SELECT AVG(total) as avg_val FROM orders)
SELECT * FROM orders, avg_total WHERE orders.total > avg_total.avg_val;
```

## Production Deployment

### Basic Production Setup

```bash
# 1. Install on production server
wget https://releases.bermuda-db.com/bermuda-db_latest_amd64.deb
sudo dpkg -i bermuda-db_latest_amd64.deb

# 2. Configure for production
sudo nano /etc/bermuda-db/config.toml
```

```toml
# Production configuration
[server]
bind_address = "0.0.0.0"
port = 8080
tls_enabled = true
tls_cert_path = "/etc/ssl/certs/bermuda-db.crt"
tls_key_path = "/etc/ssl/private/bermuda-db.key"

[storage]
data_dir = "/var/lib/bermuda-db"
max_memory = "16GB"
compression = "lz4"

[security]
auth_enabled = true
jwt_secret = "your-super-secure-secret-key"

[backup]
enabled = true
schedule = "0 2 * * *"  # Daily at 2 AM
destination = "s3://your-backup-bucket/"
```

```bash
# 3. Start and enable service
sudo systemctl start bermuda-db
sudo systemctl enable bermuda-db

# 4. Verify deployment
curl https://your-domain.com:8080/health
```

### Docker Deployment

```yaml
# docker-compose.yml
version: '3.8'
services:
  bermuda-db:
    image: bermuda-family/bermuda-db:latest
    ports:
      - "8080:8080"
    volumes:
      - bermuda-data:/var/lib/bermuda-db
      - ./config.toml:/etc/bermuda-db/config.toml
    environment:
      - BERMUDA_SECURITY_JWT_SECRET=your-secure-secret
    restart: unless-stopped
    
volumes:
  bermuda-data:
```

### Kubernetes Deployment

```bash
# Deploy with Helm
helm repo add bermuda-db https://charts.bermuda-db.com
helm install my-bermuda-db bermuda-db/bermuda-db \
  --set persistence.enabled=true \
  --set persistence.size=100Gi \
  --set auth.jwtSecret=your-secure-secret
```

## Monitoring and Maintenance

### Built-in Monitoring

Bermuda DB includes comprehensive monitoring:

- **Web Dashboard**: Real-time metrics at `http://localhost:8080/dashboard`
- **Prometheus Metrics**: Available at `http://localhost:8080/metrics`
- **Health Checks**: Endpoint at `http://localhost:8080/health`

### Key Metrics to Monitor

```bash
# Query performance
curl http://localhost:8080/api/admin/stats | jq '.performance'

# Storage utilization
curl http://localhost:8080/api/admin/stats | jq '.storage'

# Memory usage
curl http://localhost:8080/api/admin/stats | jq '.memory'
```

### Backup and Recovery

```bash
# Manual backup
bermuda-db backup --output /tmp/backup.tar.gz

# Restore from backup
sudo systemctl stop bermuda-db
bermuda-db restore --backup-path /tmp/backup.tar.gz
sudo systemctl start bermuda-db
```

## Next Steps

### Learn More

1. **Deep Dive into BQL**: Read the [BQL Language Reference](bql-reference.md)
2. **API Integration**: Explore the [REST API Documentation](api-reference.md)
3. **Production Deployment**: Follow the [Deployment Guide](deployment-guide.md)
4. **Performance Tuning**: Check the [Configuration Reference](configuration.md)
5. **Troubleshooting**: Use the [Troubleshooting Guide](troubleshooting.md)
6. **Examples**: Study real-world [Examples and Tutorials](examples.md)

### Join the Community

- **GitHub**: https://github.com/bermuda-family/bermuda-db
- **Discord**: https://discord.gg/bermuda-db
- **Documentation**: https://docs.bermuda-db.com
- **Blog**: https://blog.bermuda-db.com

### Get Support

- **Community Forum**: https://community.bermuda-db.com
- **Professional Support**: support@bermuda-family.com
- **Training**: training@bermuda-family.com

## Conclusion

Congratulations! You now have Bermuda DB up and running and understand the basics of working with the world's most advanced document database. Whether you're building a simple application or a complex enterprise system, Bermuda DB provides the performance, flexibility, and reliability you need.

The combination of BQL's powerful query capabilities, automatic optimization, and enterprise-grade features makes Bermuda DB the perfect choice for modern applications that demand both performance and developer productivity.

Happy coding with Bermuda DB! 🚀

---

*Need help? Join our [Discord community](https://discord.gg/bermuda-db) or check out our [documentation](https://docs.bermuda-db.com).*