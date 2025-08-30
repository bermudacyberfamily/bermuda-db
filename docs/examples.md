# Bermuda DB Examples and Tutorials

This guide provides practical examples and tutorials for using Bermuda DB effectively. From basic operations to advanced use cases, these examples will help you master BQL and database operations.

## Table of Contents

- [Getting Started Examples](#getting-started-examples)
- [Basic CRUD Operations](#basic-crud-operations)
- [Advanced Queries](#advanced-queries)
- [Aggregation Examples](#aggregation-examples)
- [Indexing Strategies](#indexing-strategies)
- [Application Integration](#application-integration)
- [Performance Optimization](#performance-optimization)
- [Real-World Use Cases](#real-world-use-cases)

## Getting Started Examples

### First Connection and Basic Setup

```bash
# Start Bermuda DB
sudo systemctl start bermuda-db

# Check health
curl http://localhost:8080/health

# Create your first collection
curl -X POST http://localhost:8080/api/collections \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer YOUR_JWT_TOKEN" \
  -d '{
    "name": "users",
    "schema": {
      "name": "TEXT REQUIRED",
      "email": "TEXT UNIQUE REQUIRED",
      "age": "INTEGER INDEXED",
      "created_at": "TIMESTAMP DEFAULT NOW()"
    }
  }'
```

### Basic BQL Queries

```bql
-- Create a collection with schema
CREATE COLLECTION products WITH {
  name: TEXT REQUIRED,
  price: DECIMAL INDEXED,
  category: TEXT DEFAULT "general",
  tags: ARRAY,
  in_stock: BOOLEAN DEFAULT true,
  created_at: TIMESTAMP DEFAULT NOW()
}

-- Insert sample data
INSERT INTO products VALUES 
  {
    name: "Laptop Pro",
    price: 1299.99,
    category: "electronics",
    tags: ["computer", "portable", "professional"],
    in_stock: true
  },
  {
    name: "Wireless Mouse",
    price: 29.99,
    category: "electronics", 
    tags: ["computer", "wireless", "peripheral"],
    in_stock: true
  },
  {
    name: "Coffee Mug",
    price: 12.95,
    category: "kitchen",
    tags: ["ceramic", "dishwasher-safe"],
    in_stock: false
  }

-- Query the data
SELECT * FROM products WHERE price > 25.00;

SELECT name, price 
FROM products 
WHERE category = "electronics" 
ORDER BY price DESC;
```

## Basic CRUD Operations

### Create (Insert)

```bql
-- Insert single document
INSERT INTO users VALUES {
  name: "Alice Johnson",
  email: "alice@example.com",
  age: 30,
  profile: {
    bio: "Software engineer passionate about databases",
    skills: ["Python", "Rust", "BQL"],
    preferences: {
      theme: "dark",
      notifications: true
    }
  },
  address: {
    street: "123 Tech Street",
    city: "San Francisco",
    state: "CA",
    country: "USA"
  }
}

-- Insert multiple documents
INSERT INTO orders VALUES
  {
    user_id: "user_123",
    items: [
      {product_id: "prod_001", quantity: 2, price: 29.99},
      {product_id: "prod_002", quantity: 1, price: 199.99}
    ],
    total: 259.97,
    status: "pending",
    shipping_address: {
      street: "456 Order Ave",
      city: "New York",
      state: "NY"
    }
  },
  {
    user_id: "user_456", 
    items: [
      {product_id: "prod_003", quantity: 1, price: 79.99}
    ],
    total: 79.99,
    status: "completed"
  }

-- Insert with generated ID
INSERT INTO sessions (_id: UUID()) VALUES {
  user_id: "user_123",
  started_at: NOW(),
  ip_address: "192.168.1.100",
  user_agent: "Mozilla/5.0..."
}
```

### Read (Select)

```bql
-- Basic selects
SELECT * FROM users;
SELECT name, email, age FROM users;

-- Filtering
SELECT * FROM users WHERE age > 25;
SELECT * FROM users WHERE age BETWEEN 20 AND 40;
SELECT * FROM users WHERE name LIKE "A%";

-- Nested field access
SELECT name, profile.bio, address.city 
FROM users 
WHERE address.country = "USA";

-- Array operations
SELECT * FROM products WHERE tags CONTAINS "electronics";
SELECT * FROM products WHERE ARRAY_LENGTH(tags) > 2;

-- Complex filtering
SELECT name, email, profile.skills
FROM users 
WHERE age > 25 
  AND address.city IN ("San Francisco", "New York", "Austin")
  AND profile.skills CONTAINS "Rust"
ORDER BY age DESC
LIMIT 10;

-- Date filtering
SELECT * FROM orders 
WHERE created_at >= DATE "2023-01-01"
  AND created_at < DATE "2024-01-01";

SELECT * FROM sessions
WHERE started_at >= DATE_SUB(NOW(), INTERVAL 7 DAY);
```

### Update

```bql
-- Simple updates
UPDATE users 
SET age = 31 
WHERE email = "alice@example.com";

-- Multiple field updates
UPDATE users 
SET 
  profile.bio = "Senior software engineer",
  profile.skills = ARRAY_APPEND(profile.skills, "BQL"),
  updated_at = NOW()
WHERE _id = "user_123";

-- Nested field updates
UPDATE users 
SET address.city = "Austin", address.state = "TX"
WHERE name = "Alice Johnson";

-- Conditional updates
UPDATE products 
SET 
  price = price * 0.9,
  tags = ARRAY_APPEND(tags, "sale")
WHERE category = "electronics" AND in_stock = true;

-- Array manipulation
UPDATE users 
SET profile.skills = ARRAY_REMOVE(profile.skills, "Python")
WHERE email = "alice@example.com";

-- Increment counters
UPDATE products 
SET view_count = COALESCE(view_count, 0) + 1
WHERE _id = "prod_123";

-- Bulk updates with complex conditions
UPDATE orders 
SET 
  status = "shipped",
  shipped_at = NOW(),
  tracking_number = CONCAT("TRACK", UPPER(RANDOM_STRING(8)))
WHERE status = "processing" 
  AND total > 100 
  AND DATE_DIFF(NOW(), created_at) <= 1;
```

### Delete

```bql
-- Simple deletes
DELETE FROM users WHERE email = "old_user@example.com";

-- Conditional deletes
DELETE FROM sessions 
WHERE started_at < DATE_SUB(NOW(), INTERVAL 30 DAY);

DELETE FROM orders 
WHERE status = "cancelled" 
  AND created_at < DATE_SUB(NOW(), INTERVAL 90 DAY);

-- Delete with complex conditions
DELETE FROM products 
WHERE in_stock = false 
  AND price < 10 
  AND ARRAY_LENGTH(tags) = 0;

-- Delete all documents (use with caution)
DELETE FROM temp_data;
```

## Advanced Queries

### Joins and Relationships

```bql
-- Inner join
SELECT 
  u.name as customer_name,
  u.email,
  o.total,
  o.status,
  o.created_at as order_date
FROM users u
JOIN orders o ON u._id = o.user_id
WHERE o.status = "completed"
ORDER BY o.created_at DESC;

-- Left join to find users without orders
SELECT 
  u.name,
  u.email,
  COUNT(o._id) as order_count
FROM users u
LEFT JOIN orders o ON u._id = o.user_id
GROUP BY u._id, u.name, u.email
HAVING COUNT(o._id) = 0;

-- Multiple joins
SELECT 
  u.name as customer,
  o.created_at as order_date,
  oi.product_id,
  p.name as product_name,
  oi.quantity,
  oi.price
FROM users u
JOIN orders o ON u._id = o.user_id
JOIN order_items oi ON o._id = oi.order_id
JOIN products p ON oi.product_id = p._id
WHERE o.status = "completed"
  AND o.created_at >= DATE_SUB(NOW(), INTERVAL 30 DAY)
ORDER BY o.created_at DESC, u.name;

-- Self-join for hierarchical data
SELECT 
  e.name as employee,
  m.name as manager
FROM employees e
LEFT JOIN employees m ON e.manager_id = m._id
ORDER BY m.name, e.name;
```

### Subqueries

```bql
-- Subquery in WHERE clause
SELECT name, email
FROM users 
WHERE _id IN (
  SELECT user_id 
  FROM orders 
  WHERE total > 500 
    AND status = "completed"
);

-- Subquery in SELECT clause
SELECT 
  name,
  email,
  (SELECT COUNT(*) 
   FROM orders 
   WHERE user_id = users._id) as order_count,
  (SELECT MAX(total) 
   FROM orders 
   WHERE user_id = users._id) as largest_order
FROM users
WHERE age > 25;

-- Correlated subquery
SELECT name, price
FROM products p1
WHERE price > (
  SELECT AVG(price) 
  FROM products p2 
  WHERE p2.category = p1.category
);

-- EXISTS subquery
SELECT *
FROM users u
WHERE EXISTS (
  SELECT 1 
  FROM orders o 
  WHERE o.user_id = u._id 
    AND o.total > 1000
);

-- NOT EXISTS for negative conditions
SELECT *
FROM products p
WHERE NOT EXISTS (
  SELECT 1 
  FROM order_items oi 
  WHERE oi.product_id = p._id
    AND oi.created_at >= DATE_SUB(NOW(), INTERVAL 90 DAY)
);
```

### Window Functions

```bql
-- Ranking functions
SELECT 
  name,
  category,
  price,
  ROW_NUMBER() OVER (ORDER BY price DESC) as overall_rank,
  ROW_NUMBER() OVER (PARTITION BY category ORDER BY price DESC) as category_rank,
  DENSE_RANK() OVER (ORDER BY price DESC) as price_rank
FROM products
ORDER BY price DESC;

-- Running totals and moving averages
SELECT 
  DATE_TRUNC('day', created_at) as day,
  SUM(total) as daily_revenue,
  SUM(SUM(total)) OVER (
    ORDER BY DATE_TRUNC('day', created_at)
    ROWS UNBOUNDED PRECEDING
  ) as running_total,
  AVG(SUM(total)) OVER (
    ORDER BY DATE_TRUNC('day', created_at)
    ROWS BETWEEN 6 PRECEDING AND CURRENT ROW
  ) as moving_7day_avg
FROM orders
WHERE created_at >= DATE_SUB(NOW(), INTERVAL 30 DAY)
GROUP BY DATE_TRUNC('day', created_at)
ORDER BY day;

-- Percentile calculations
SELECT 
  name,
  price,
  PERCENT_RANK() OVER (ORDER BY price) as price_percentile,
  NTILE(4) OVER (ORDER BY price) as price_quartile
FROM products
WHERE in_stock = true;
```

## Aggregation Examples

### Basic Aggregations

```bql
-- Simple counts and sums
SELECT 
  COUNT(*) as total_users,
  COUNT(DISTINCT email) as unique_emails,
  AVG(age) as average_age,
  MIN(age) as youngest,
  MAX(age) as oldest
FROM users;

-- Category analysis
SELECT 
  category,
  COUNT(*) as product_count,
  AVG(price) as avg_price,
  MIN(price) as min_price,
  MAX(price) as max_price,
  SUM(CASE WHEN in_stock THEN 1 ELSE 0 END) as in_stock_count
FROM products
GROUP BY category
ORDER BY avg_price DESC;

-- Time-based aggregations
SELECT 
  DATE_TRUNC('month', created_at) as month,
  COUNT(*) as order_count,
  SUM(total) as revenue,
  AVG(total) as avg_order_value
FROM orders
WHERE created_at >= DATE_SUB(NOW(), INTERVAL 12 MONTH)
GROUP BY DATE_TRUNC('month', created_at)
ORDER BY month;
```

### Advanced Aggregations with HAVING

```bql
-- Find high-value customers
SELECT 
  user_id,
  COUNT(*) as order_count,
  SUM(total) as total_spent,
  AVG(total) as avg_order_value
FROM orders
WHERE status = "completed"
GROUP BY user_id
HAVING COUNT(*) >= 5 AND SUM(total) > 1000
ORDER BY total_spent DESC;

-- Product performance analysis
SELECT 
  category,
  COUNT(*) as product_count,
  AVG(price) as avg_price
FROM products
GROUP BY category
HAVING COUNT(*) > 10 AND AVG(price) > 50
ORDER BY avg_price DESC;
```

### Pipeline Aggregations

```bql
-- Advanced sales analysis pipeline
PIPELINE FROM orders
| MATCH status = "completed"
| MATCH created_at >= DATE_SUB(NOW(), INTERVAL 90 DAY)
| PROJECT {
    user_id,
    total,
    month: DATE_TRUNC('month', created_at),
    items_count: ARRAY_LENGTH(items)
  }
| GROUP BY user_id, month {
    monthly_orders: COUNT(*),
    monthly_revenue: SUM(total),
    avg_items_per_order: AVG(items_count)
  }
| MATCH monthly_revenue > 100
| JOIN users ON users._id = user_id
| PROJECT {
    customer_name: users.name,
    customer_email: users.email,
    month,
    monthly_orders,
    monthly_revenue,
    avg_items_per_order,
    customer_tier: CASE 
      WHEN monthly_revenue > 1000 THEN "platinum"
      WHEN monthly_revenue > 500 THEN "gold"
      WHEN monthly_revenue > 200 THEN "silver"
      ELSE "bronze"
    END
  }
| SORT monthly_revenue DESC
| LIMIT 100;

-- Product recommendation pipeline
PIPELINE FROM order_items
| JOIN orders ON orders._id = order_id
| MATCH orders.status = "completed"
| GROUP BY product_id {
    total_sold: SUM(quantity),
    total_revenue: SUM(quantity * price),
    unique_customers: COUNT(DISTINCT orders.user_id)
  }
| MATCH total_sold > 10
| JOIN products ON products._id = product_id
| PROJECT {
    product_name: products.name,
    category: products.category,
    current_price: products.price,
    total_sold,
    total_revenue,
    unique_customers,
    popularity_score: (total_sold * 0.4) + (unique_customers * 0.6)
  }
| SORT popularity_score DESC
| LIMIT 50;
```

## Indexing Strategies

### Basic Indexes

```bql
-- Single field indexes for common queries
CREATE INDEX idx_users_email ON users (email);
CREATE INDEX idx_users_age ON users (age);
CREATE INDEX idx_orders_status ON orders (status);
CREATE INDEX idx_orders_created_at ON orders (created_at);

-- Compound indexes for multi-field queries
CREATE INDEX idx_orders_status_date ON orders (status, created_at);
CREATE INDEX idx_products_category_price ON products (category, price);
CREATE INDEX idx_users_age_city ON users (age, address.city);

-- Unique indexes for data integrity
CREATE UNIQUE INDEX idx_users_username ON users (username);
CREATE UNIQUE INDEX idx_products_sku ON products (sku);
```

### Advanced Indexing

```bql
-- Partial indexes for conditional queries
CREATE INDEX idx_active_users ON users (last_login) 
WHERE status = "active";

CREATE INDEX idx_recent_orders ON orders (created_at) 
WHERE created_at >= DATE_SUB(NOW(), INTERVAL 30 DAY);

-- Text indexes for full-text search
CREATE TEXT INDEX idx_products_search ON products (name, description);
CREATE TEXT INDEX idx_users_search ON users (name, profile.bio);

-- Sparse indexes (ignore null values)
CREATE SPARSE INDEX idx_users_phone ON users (phone);
CREATE SPARSE INDEX idx_products_sale_price ON products (sale_price);

-- Covering indexes (include additional fields)
CREATE INDEX idx_orders_covering ON orders (user_id, status) 
INCLUDE (total, created_at);
```

### Index Usage Examples

```bql
-- Queries that use indexes effectively

-- Uses idx_users_email (exact match)
SELECT * FROM users WHERE email = "alice@example.com";

-- Uses idx_orders_status_date (compound)
SELECT * FROM orders 
WHERE status = "completed" 
  AND created_at >= DATE "2023-01-01"
ORDER BY created_at DESC;

-- Uses idx_products_search (text search)
SELECT * FROM products 
WHERE MATCH(name, description) AGAINST ("wireless bluetooth headphones");

-- Uses idx_users_age for range query
SELECT * FROM users 
WHERE age BETWEEN 25 AND 35
ORDER BY age;
```

## Application Integration

### REST API Examples

#### Python Integration

```python
import requests
import json
from datetime import datetime

class BermudaDBClient:
    def __init__(self, base_url, token):
        self.base_url = base_url
        self.headers = {
            'Authorization': f'Bearer {token}',
            'Content-Type': 'application/json'
        }
    
    def execute_bql(self, query, parameters=None):
        """Execute a BQL query"""
        data = {
            'query': query,
            'parameters': parameters or {}
        }
        response = requests.post(
            f'{self.base_url}/api/query',
            headers=self.headers,
            json=data
        )
        return response.json()
    
    def create_user(self, name, email, age):
        """Create a new user"""
        query = """
        INSERT INTO users VALUES {
            name: $1,
            email: $2, 
            age: $3,
            created_at: NOW()
        }
        """
        return self.execute_bql(query, {'1': name, '2': email, '3': age})
    
    def get_user_orders(self, user_id, limit=10):
        """Get orders for a specific user"""
        query = """
        SELECT o.*, u.name as customer_name
        FROM orders o
        JOIN users u ON o.user_id = u._id
        WHERE o.user_id = $1
        ORDER BY o.created_at DESC
        LIMIT $2
        """
        return self.execute_bql(query, {'1': user_id, '2': limit})
    
    def get_sales_analytics(self, days=30):
        """Get sales analytics for the past N days"""
        query = """
        PIPELINE FROM orders
        | MATCH status = "completed"
        | MATCH created_at >= DATE_SUB(NOW(), INTERVAL $1 DAY)
        | GROUP BY DATE_TRUNC('day', created_at) {
            date: DATE_TRUNC('day', created_at),
            revenue: SUM(total),
            order_count: COUNT(*),
            avg_order_value: AVG(total)
          }
        | SORT date DESC
        """
        return self.execute_bql(query, {'1': days})

# Usage example
client = BermudaDBClient('http://localhost:8080', 'your_jwt_token')

# Create a user
result = client.create_user("John Doe", "john@example.com", 28)
print(f"User created: {result}")

# Get analytics
analytics = client.get_sales_analytics(7)
print(f"7-day analytics: {analytics}")
```

#### JavaScript/Node.js Integration

```javascript
const axios = require('axios');

class BermudaDBClient {
    constructor(baseUrl, token) {
        this.baseUrl = baseUrl;
        this.headers = {
            'Authorization': `Bearer ${token}`,
            'Content-Type': 'application/json'
        };
    }

    async executeBQL(query, parameters = {}) {
        try {
            const response = await axios.post(
                `${this.baseUrl}/api/query`,
                { query, parameters },
                { headers: this.headers }
            );
            return response.data;
        } catch (error) {
            throw new Error(`BQL Error: ${error.response?.data?.message || error.message}`);
        }
    }

    async createProduct(name, price, category, tags = []) {
        const query = `
            INSERT INTO products VALUES {
                name: $1,
                price: $2,
                category: $3,
                tags: $4,
                created_at: NOW(),
                in_stock: true
            }
        `;
        return this.executeBQL(query, {
            '1': name,
            '2': price, 
            '3': category,
            '4': tags
        });
    }

    async searchProducts(searchTerm, category = null, minPrice = null, maxPrice = null) {
        let query = `
            SELECT name, price, category, tags
            FROM products 
            WHERE in_stock = true
        `;
        const params = {};
        let paramCount = 0;

        if (searchTerm) {
            paramCount++;
            query += ` AND MATCH(name, description) AGAINST ($${paramCount})`;
            params[paramCount] = searchTerm;
        }

        if (category) {
            paramCount++;
            query += ` AND category = $${paramCount}`;
            params[paramCount] = category;
        }

        if (minPrice !== null) {
            paramCount++;
            query += ` AND price >= $${paramCount}`;
            params[paramCount] = minPrice;
        }

        if (maxPrice !== null) {
            paramCount++;
            query += ` AND price <= $${paramCount}`;
            params[paramCount] = maxPrice;
        }

        query += ` ORDER BY price ASC LIMIT 50`;

        return this.executeBQL(query, params);
    }

    async getCustomerInsights(customerId) {
        const query = `
            PIPELINE FROM orders
            | MATCH user_id = $1 AND status = "completed"
            | PROJECT {
                total,
                items_count: ARRAY_LENGTH(items),
                month: DATE_TRUNC('month', created_at),
                category: (
                    SELECT DISTINCT p.category
                    FROM order_items oi
                    JOIN products p ON oi.product_id = p._id
                    WHERE oi.order_id = orders._id
                )
              }
            | GROUP BY month {
                monthly_orders: COUNT(*),
                monthly_spent: SUM(total),
                avg_items: AVG(items_count),
                categories: ARRAY_AGG(DISTINCT category)
              }
            | SORT month DESC
            | LIMIT 12
        `;
        return this.executeBQL(query, {'1': customerId});
    }
}

// Usage example
const client = new BermudaDBClient('http://localhost:8080', process.env.BERMUDA_TOKEN);

async function example() {
    try {
        // Create a product
        await client.createProduct(
            "Wireless Headphones", 
            149.99, 
            "electronics", 
            ["wireless", "bluetooth", "audio"]
        );

        // Search products
        const products = await client.searchProducts("wireless", "electronics", 50, 200);
        console.log("Found products:", products);

        // Get customer insights
        const insights = await client.getCustomerInsights("user_123");
        console.log("Customer insights:", insights);
    } catch (error) {
        console.error("Error:", error.message);
    }
}

example();
```

### WebSocket Real-time Integration

```javascript
// Real-time updates with WebSocket
const WebSocket = require('ws');

class BermudaDBRealtime {
    constructor(wsUrl, token) {
        this.ws = new WebSocket(wsUrl, {
            headers: { 'Authorization': `Bearer ${token}` }
        });
        this.subscriptions = new Map();
    }

    connect() {
        return new Promise((resolve, reject) => {
            this.ws.on('open', () => {
                console.log('Connected to Bermuda DB WebSocket');
                resolve();
            });

            this.ws.on('message', (data) => {
                const message = JSON.parse(data);
                this.handleMessage(message);
            });

            this.ws.on('error', reject);
        });
    }

    subscribeToCollection(collection, filter = {}, callback) {
        const subscriptionId = `${collection}_${Date.now()}`;
        this.subscriptions.set(subscriptionId, callback);

        this.ws.send(JSON.stringify({
            type: 'subscribe',
            subscription_id: subscriptionId,
            collection: collection,
            filter: filter
        }));

        return subscriptionId;
    }

    subscribeToLiveQuery(query, callback, refreshInterval = 5000) {
        const subscriptionId = `query_${Date.now()}`;
        this.subscriptions.set(subscriptionId, callback);

        this.ws.send(JSON.stringify({
            type: 'live_query',
            subscription_id: subscriptionId,
            query: query,
            refresh_interval: refreshInterval
        }));

        return subscriptionId;
    }

    handleMessage(message) {
        const callback = this.subscriptions.get(message.subscription_id);
        if (callback) {
            callback(message);
        }
    }

    unsubscribe(subscriptionId) {
        this.subscriptions.delete(subscriptionId);
        this.ws.send(JSON.stringify({
            type: 'unsubscribe',
            subscription_id: subscriptionId
        }));
    }
}

// Usage example
async function realtimeExample() {
    const realtime = new BermudaDBRealtime('ws://localhost:8081', 'your_token');
    await realtime.connect();

    // Subscribe to new orders
    realtime.subscribeToCollection('orders', {}, (message) => {
        if (message.type === 'insert') {
            console.log('New order received:', message.document);
            // Update UI, send notifications, etc.
        }
    });

    // Live dashboard query
    realtime.subscribeToLiveQuery(
        `SELECT 
            COUNT(*) as total_orders,
            SUM(total) as revenue,
            AVG(total) as avg_order
         FROM orders 
         WHERE DATE(created_at) = CURRENT_DATE`,
        (message) => {
            console.log('Dashboard update:', message.results);
            // Update real-time dashboard
        },
        10000 // Update every 10 seconds
    );
}
```

## Performance Optimization

### Query Optimization Examples

```bql
-- Slow query example
SELECT u.name, COUNT(o._id) as order_count
FROM users u
LEFT JOIN orders o ON u._id = o.user_id
WHERE u.created_at >= DATE_SUB(NOW(), INTERVAL 365 DAY)
GROUP BY u._id, u.name
ORDER BY order_count DESC;

-- Optimized version with proper indexing
-- First create indexes:
CREATE INDEX idx_users_created_at ON users (created_at);
CREATE INDEX idx_orders_user_id ON orders (user_id);

-- Then use optimized query
SELECT u.name, COALESCE(stats.order_count, 0) as order_count
FROM users u
LEFT JOIN (
  SELECT 
    user_id,
    COUNT(*) as order_count
  FROM orders
  GROUP BY user_id
) stats ON u._id = stats.user_id
WHERE u.created_at >= DATE_SUB(NOW(), INTERVAL 365 DAY)
ORDER BY COALESCE(stats.order_count, 0) DESC;
```

### Batch Operations

```bql
-- Efficient bulk inserts
INSERT INTO products VALUES
  {name: "Product 1", price: 19.99, category: "electronics"},
  {name: "Product 2", price: 29.99, category: "electronics"},
  {name: "Product 3", price: 39.99, category: "electronics"},
  -- ... more products
  {name: "Product 1000", price: 999.99, category: "premium"};

-- Batch updates using CASE
UPDATE products 
SET price = CASE 
  WHEN category = "electronics" THEN price * 0.9
  WHEN category = "books" THEN price * 0.8
  WHEN category = "clothing" THEN price * 0.85
  ELSE price * 0.95
END,
updated_at = NOW()
WHERE in_stock = true;

-- Efficient data migration
INSERT INTO users_archive 
SELECT * FROM users 
WHERE last_login < DATE_SUB(NOW(), INTERVAL 2 YEAR);

DELETE FROM users 
WHERE last_login < DATE_SUB(NOW(), INTERVAL 2 YEAR);
```

## Real-World Use Cases

### E-commerce Platform

```bql
-- Product catalog with full-text search
CREATE COLLECTION products WITH {
  name: TEXT REQUIRED,
  description: TEXT,
  price: DECIMAL INDEXED,
  sale_price: DECIMAL,
  category: TEXT INDEXED,
  brand: TEXT INDEXED,
  sku: TEXT UNIQUE REQUIRED,
  images: ARRAY,
  specifications: OBJECT,
  inventory: {
    quantity: INTEGER DEFAULT 0,
    reserved: INTEGER DEFAULT 0,
    available: INTEGER GENERATED AS (quantity - reserved)
  },
  ratings: {
    average: DECIMAL DEFAULT 0,
    count: INTEGER DEFAULT 0
  },
  tags: ARRAY,
  status: TEXT DEFAULT "active",
  created_at: TIMESTAMP DEFAULT NOW(),
  updated_at: TIMESTAMP DEFAULT NOW()
}

-- Create optimized indexes
CREATE TEXT INDEX idx_products_search ON products (name, description, brand);
CREATE INDEX idx_products_category_price ON products (category, price);
CREATE INDEX idx_products_brand_status ON products (brand, status);

-- Shopping cart management
CREATE COLLECTION carts WITH {
  user_id: TEXT INDEXED,
  items: ARRAY REQUIRED,
  total: DECIMAL DEFAULT 0,
  currency: TEXT DEFAULT "USD",
  expires_at: TIMESTAMP,
  created_at: TIMESTAMP DEFAULT NOW(),
  updated_at: TIMESTAMP DEFAULT NOW()
}

-- Product search with filters
SELECT 
  _id,
  name,
  price,
  COALESCE(sale_price, price) as effective_price,
  brand,
  ratings.average as rating,
  inventory.available > 0 as in_stock
FROM products
WHERE status = "active"
  AND category = "electronics"
  AND price BETWEEN 50 AND 500
  AND inventory.available > 0
  AND MATCH(name, description) AGAINST ("wireless bluetooth")
ORDER BY ratings.average DESC, price ASC
LIMIT 20;

-- Inventory management query
SELECT 
  category,
  COUNT(*) as total_products,
  SUM(inventory.quantity) as total_inventory,
  SUM(inventory.reserved) as total_reserved,
  SUM(inventory.available) as total_available,
  AVG(price) as avg_price
FROM products
WHERE status = "active"
GROUP BY category
HAVING SUM(inventory.available) < 100
ORDER BY total_available ASC;
```

### Analytics and Reporting

```bql
-- Sales analytics dashboard
PIPELINE FROM orders
| MATCH status = "completed"
| MATCH created_at >= DATE_SUB(NOW(), INTERVAL 30 DAY)
| PROJECT {
    date: DATE_TRUNC('day', created_at),
    total,
    user_id,
    items_count: ARRAY_LENGTH(items)
  }
| GROUP BY date {
    daily_revenue: SUM(total),
    daily_orders: COUNT(*),
    unique_customers: COUNT(DISTINCT user_id),
    avg_order_value: AVG(total),
    avg_items_per_order: AVG(items_count)
  }
| PROJECT {
    date,
    daily_revenue,
    daily_orders,
    unique_customers,
    avg_order_value,
    avg_items_per_order,
    revenue_growth: (daily_revenue - LAG(daily_revenue) OVER (ORDER BY date)) / LAG(daily_revenue) OVER (ORDER BY date) * 100
  }
| SORT date DESC;

-- Customer segmentation
PIPELINE FROM orders
| MATCH status = "completed"
| MATCH created_at >= DATE_SUB(NOW(), INTERVAL 90 DAY)
| GROUP BY user_id {
    total_orders: COUNT(*),
    total_spent: SUM(total),
    avg_order_value: AVG(total),
    first_order: MIN(created_at),
    last_order: MAX(created_at)
  }
| PROJECT {
    user_id,
    total_orders,
    total_spent,
    avg_order_value,
    customer_lifetime_days: DATE_DIFF(last_order, first_order),
    segment: CASE
      WHEN total_spent > 1000 AND total_orders >= 10 THEN "VIP"
      WHEN total_spent > 500 AND total_orders >= 5 THEN "Loyal"
      WHEN total_spent > 100 AND total_orders >= 2 THEN "Regular"
      ELSE "New"
    END
  }
| GROUP BY segment {
    customer_count: COUNT(*),
    avg_spent: AVG(total_spent),
    avg_orders: AVG(total_orders),
    total_revenue: SUM(total_spent)
  }
| SORT total_revenue DESC;
```

### User Management System

```bql
-- Comprehensive user profile
CREATE COLLECTION users WITH {
  username: TEXT UNIQUE REQUIRED,
  email: TEXT UNIQUE REQUIRED,
  password_hash: TEXT REQUIRED,
  profile: {
    first_name: TEXT,
    last_name: TEXT,
    avatar_url: TEXT,
    bio: TEXT,
    location: TEXT,
    website: TEXT,
    social_links: OBJECT
  },
  preferences: {
    theme: TEXT DEFAULT "light",
    language: TEXT DEFAULT "en",
    timezone: TEXT,
    notifications: {
      email: BOOLEAN DEFAULT true,
      push: BOOLEAN DEFAULT true,
      sms: BOOLEAN DEFAULT false
    }
  },
  security: {
    two_factor_enabled: BOOLEAN DEFAULT false,
    backup_codes: ARRAY,
    trusted_devices: ARRAY,
    password_changed_at: TIMESTAMP
  },
  metadata: {
    last_login: TIMESTAMP,
    login_count: INTEGER DEFAULT 0,
    ip_addresses: ARRAY,
    user_agent: TEXT
  },
  status: TEXT DEFAULT "active",
  role: TEXT DEFAULT "user",
  created_at: TIMESTAMP DEFAULT NOW(),
  updated_at: TIMESTAMP DEFAULT NOW()
}

-- Activity logging
CREATE COLLECTION user_activities WITH {
  user_id: TEXT INDEXED REQUIRED,
  action: TEXT INDEXED REQUIRED,
  resource: TEXT,
  details: OBJECT,
  ip_address: TEXT,
  user_agent: TEXT,
  timestamp: TIMESTAMP DEFAULT NOW()
}

-- User activity analysis
SELECT 
  u.username,
  u.profile.first_name,
  u.profile.last_name,
  COUNT(a._id) as activity_count,
  MAX(a.timestamp) as last_activity,
  ARRAY_AGG(DISTINCT a.action) as actions_performed
FROM users u
LEFT JOIN user_activities a ON u._id = a.user_id
WHERE a.timestamp >= DATE_SUB(NOW(), INTERVAL 30 DAY)
GROUP BY u._id, u.username, u.profile.first_name, u.profile.last_name
HAVING COUNT(a._id) > 0
ORDER BY activity_count DESC
LIMIT 50;
```

These examples demonstrate the power and flexibility of Bermuda DB and BQL for real-world applications. The combination of document flexibility, SQL-like queries, and high performance makes it ideal for modern applications.