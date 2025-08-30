# BQL (Bermuda Query Language) Reference

BQL is Bermuda DB's powerful query language that combines the simplicity of SQL with the flexibility of document databases. It provides intuitive syntax for complex operations while maintaining superior performance.

## Table of Contents

- [Basic Syntax](#basic-syntax)
- [Data Types](#data-types)
- [Collections](#collections)
- [Documents](#documents)
- [Queries](#queries)
- [Aggregation](#aggregation)
- [Indexes](#indexes)
- [Functions](#functions)
- [Operators](#operators)
- [Transactions](#transactions)

## Basic Syntax

### Comments
```bql
-- Single line comment
/* Multi-line
   comment */
```

### Identifiers
- Collection names: `users`, `product_catalog`, `user_sessions`
- Field names: `name`, `email`, `profile.address.city`
- Case-sensitive by default

### Literals
```bql
-- String literals
"Hello World"
'Single quotes also work'

-- Numeric literals
42              -- Integer
3.14159         -- Decimal
1.5e10          -- Scientific notation

-- Boolean literals
true
false

-- Null literal
null

-- Date/Time literals
DATE "2023-12-25"
TIMESTAMP "2023-12-25T10:30:00Z"
```

## Data Types

BQL supports rich data types for flexible document storage:

### Primitive Types
- `TEXT` - UTF-8 strings
- `INTEGER` - 64-bit signed integers
- `DECIMAL` - High-precision decimal numbers
- `BOOLEAN` - true/false values
- `TIMESTAMP` - Date and time with timezone
- `DATE` - Date only
- `BINARY` - Binary data (base64 encoded in JSON)

### Complex Types
- `OBJECT` - Nested documents with key-value pairs
- `ARRAY` - Ordered lists of values
- `NULL` - Represents absence of value

### Type Examples
```bql
{
  name: "Alice Johnson",                    -- TEXT
  age: 30,                                  -- INTEGER
  salary: 75000.50,                         -- DECIMAL
  active: true,                             -- BOOLEAN
  created_at: TIMESTAMP "2023-01-15T09:30:00Z", -- TIMESTAMP
  birth_date: DATE "1993-05-20",           -- DATE
  profile: {                               -- OBJECT
    bio: "Software engineer",
    skills: ["Rust", "Python", "BQL"]      -- ARRAY
  },
  avatar: null                             -- NULL
}
```

## Collections

Collections are containers for documents, similar to tables in SQL or collections in MongoDB.

### Creating Collections
```bql
-- Simple collection
CREATE COLLECTION users

-- Collection with schema constraints
CREATE COLLECTION products WITH {
  name: TEXT REQUIRED,
  price: DECIMAL INDEXED,
  category: TEXT DEFAULT "uncategorized",
  tags: ARRAY,
  created_at: TIMESTAMP DEFAULT NOW()
}

-- Collection with advanced options
CREATE COLLECTION orders WITH {
  order_id: TEXT UNIQUE REQUIRED,
  customer_email: TEXT INDEXED,
  items: ARRAY REQUIRED,
  total: DECIMAL INDEXED,
  status: TEXT DEFAULT "pending"
} OPTIONS {
  max_size: "10GB",
  compression: "lz4",
  ttl_field: "created_at",
  ttl_seconds: 2592000  -- 30 days
}
```

### Listing Collections
```bql
SHOW COLLECTIONS
SHOW COLLECTIONS LIKE "user%"
```

### Collection Information
```bql
DESCRIBE users
SHOW STATS FOR users
```

### Dropping Collections
```bql
DROP COLLECTION temp_data
DROP COLLECTION IF EXISTS old_logs
```

## Documents

Documents are the primary data structure in Bermuda DB, stored as flexible JSON-like objects.

### Inserting Documents
```bql
-- Insert single document
INSERT INTO users VALUES {
  name: "John Doe",
  email: "john@example.com",
  age: 28,
  preferences: {
    theme: "dark",
    language: "en"
  }
}

-- Insert multiple documents
INSERT INTO users VALUES 
  { name: "Alice", email: "alice@example.com", age: 25 },
  { name: "Bob", email: "bob@example.com", age: 32 },
  { name: "Carol", email: "carol@example.com", age: 29 }

-- Insert with specific ID
INSERT INTO users (_id: "user_123") VALUES {
  name: "Admin User",
  role: "administrator"
}
```

### Updating Documents
```bql
-- Update specific fields
UPDATE users 
SET age = 29, profile.last_login = NOW()
WHERE email = "john@example.com"

-- Update with complex operations
UPDATE products 
SET 
  price = price * 1.10,  -- Increase price by 10%
  tags = ARRAY_APPEND(tags, "sale"),
  updated_at = NOW()
WHERE category = "electronics"

-- Conditional updates
UPDATE users 
SET status = "premium"
WHERE age > 25 AND orders_count >= 10

-- Update nested fields
UPDATE users 
SET profile.address.city = "San Francisco"
WHERE _id = "user_123"
```

### Deleting Documents
```bql
-- Delete with simple condition
DELETE FROM users WHERE email = "old@example.com"

-- Delete with complex conditions
DELETE FROM sessions 
WHERE created_at < DATE_SUB(NOW(), INTERVAL 30 DAY)
  AND status = "expired"

-- Delete all documents (use with caution)
DELETE FROM temp_collection
```

## Queries

### Basic SELECT
```bql
-- Select all fields
SELECT * FROM users

-- Select specific fields
SELECT name, email, age FROM users

-- Select with aliases
SELECT 
  name AS full_name, 
  email AS contact_email,
  age AS years_old 
FROM users
```

### WHERE Clauses
```bql
-- Simple conditions
SELECT * FROM users WHERE age > 25
SELECT * FROM products WHERE price BETWEEN 10.00 AND 100.00
SELECT * FROM users WHERE name LIKE "John%"

-- Complex conditions
SELECT * FROM users 
WHERE (age > 25 OR status = "premium") 
  AND email LIKE "%@company.com"
  AND created_at >= DATE "2023-01-01"

-- Nested field access
SELECT * FROM users WHERE profile.address.country = "USA"
SELECT * FROM orders WHERE items[0].product_id = "prod_123"
```

### Sorting
```bql
-- Single field sorting
SELECT * FROM users ORDER BY age DESC
SELECT * FROM products ORDER BY price ASC

-- Multiple field sorting
SELECT * FROM users 
ORDER BY age DESC, created_at ASC, name

-- Sorting with expressions
SELECT * FROM products 
ORDER BY price * quantity DESC
```

### Limiting Results
```bql
-- Simple limit
SELECT * FROM users LIMIT 10

-- Pagination with offset
SELECT * FROM products LIMIT 20 OFFSET 100

-- Top N with conditions
SELECT * FROM orders 
WHERE status = "completed" 
ORDER BY total DESC 
LIMIT 5
```

### Joins
```bql
-- Inner join
SELECT u.name, o.total, o.status
FROM users u
JOIN orders o ON u._id = o.user_id
WHERE o.status = "completed"

-- Left join
SELECT u.name, COUNT(o._id) as order_count
FROM users u
LEFT JOIN orders o ON u._id = o.user_id
GROUP BY u._id, u.name

-- Multiple joins
SELECT 
  u.name,
  o.order_date,
  p.product_name,
  oi.quantity
FROM users u
JOIN orders o ON u._id = o.user_id
JOIN order_items oi ON o._id = oi.order_id
JOIN products p ON oi.product_id = p._id
WHERE o.status = "completed"
```

### Subqueries
```bql
-- Subquery in WHERE
SELECT * FROM users 
WHERE _id IN (
  SELECT user_id FROM orders 
  WHERE total > 1000
)

-- Subquery in SELECT
SELECT 
  name,
  email,
  (SELECT COUNT(*) FROM orders WHERE user_id = users._id) as order_count
FROM users

-- Correlated subquery
SELECT * FROM products p1
WHERE price > (
  SELECT AVG(price) 
  FROM products p2 
  WHERE p2.category = p1.category
)
```

## Aggregation

### Basic Aggregation
```bql
-- Count documents
SELECT COUNT(*) FROM users
SELECT COUNT(DISTINCT email) FROM users

-- Numeric aggregations
SELECT 
  AVG(age) as average_age,
  MIN(age) as youngest,
  MAX(age) as oldest,
  SUM(order_total) as total_revenue
FROM users

-- String aggregations
SELECT 
  STRING_AGG(name, ", ") as all_names,
  ARRAY_AGG(email) as email_list
FROM users
```

### GROUP BY
```bql
-- Simple grouping
SELECT category, COUNT(*) as product_count
FROM products
GROUP BY category

-- Multiple field grouping
SELECT 
  status, 
  DATE_TRUNC('month', created_at) as month,
  COUNT(*) as order_count,
  AVG(total) as avg_total
FROM orders
GROUP BY status, DATE_TRUNC('month', created_at)
ORDER BY month DESC, status
```

### HAVING Clause
```bql
-- Filter aggregated results
SELECT category, AVG(price) as avg_price
FROM products
GROUP BY category
HAVING AVG(price) > 50.00

-- Complex having conditions
SELECT 
  user_id,
  COUNT(*) as order_count,
  SUM(total) as total_spent
FROM orders
GROUP BY user_id
HAVING COUNT(*) >= 5 AND SUM(total) > 1000
```

### Pipeline Aggregation
```bql
-- Advanced pipeline operations
PIPELINE FROM orders
| MATCH status = "completed"
| GROUP BY user_id {
    total_orders: COUNT(*),
    total_spent: SUM(total),
    avg_order: AVG(total)
  }
| MATCH total_orders >= 5
| JOIN users ON users._id = user_id
| PROJECT {
    customer_name: users.name,
    total_orders,
    total_spent,
    avg_order,
    customer_tier: CASE 
      WHEN total_spent > 10000 THEN "platinum"
      WHEN total_spent > 5000 THEN "gold"
      WHEN total_spent > 1000 THEN "silver"
      ELSE "bronze"
    END
  }
| SORT total_spent DESC
```

## Indexes

### Creating Indexes
```bql
-- Simple index
CREATE INDEX idx_email ON users (email)

-- Compound index
CREATE INDEX idx_age_status ON users (age, status)

-- Partial index with condition
CREATE INDEX idx_active_users ON users (email) 
WHERE status = "active"

-- Text index for full-text search
CREATE TEXT INDEX idx_product_search ON products (name, description)

-- Unique index
CREATE UNIQUE INDEX idx_username ON users (username)

-- Sparse index (ignores null values)
CREATE SPARSE INDEX idx_phone ON users (phone)
```

### Index Management
```bql
-- List indexes
SHOW INDEXES ON users
SHOW INDEXES

-- Drop index
DROP INDEX idx_email ON users
DROP INDEX IF EXISTS idx_old_field ON users

-- Rebuild index
REINDEX idx_email ON users
REINDEX ALL ON users
```

## Functions

### String Functions
```bql
-- Case conversion
SELECT UPPER(name), LOWER(email) FROM users

-- String manipulation
SELECT 
  SUBSTRING(name, 1, 10) as short_name,
  LENGTH(description) as desc_length,
  TRIM(title) as clean_title
FROM products

-- Pattern matching
SELECT * FROM users 
WHERE REGEX_MATCH(email, "^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$")
```

### Date/Time Functions
```bql
-- Current date/time
SELECT NOW(), CURRENT_DATE(), CURRENT_TIME()

-- Date arithmetic
SELECT 
  created_at,
  DATE_ADD(created_at, INTERVAL 30 DAY) as expires_at,
  DATE_DIFF(NOW(), created_at) as days_old
FROM orders

-- Date formatting
SELECT 
  DATE_FORMAT(created_at, "%Y-%m-%d") as date_only,
  DATE_TRUNC('month', created_at) as month_start
FROM events
```

### Array Functions
```bql
-- Array operations
SELECT 
  ARRAY_LENGTH(tags) as tag_count,
  ARRAY_CONTAINS(tags, "featured") as is_featured,
  ARRAY_SLICE(tags, 0, 3) as first_tags
FROM products

-- Array aggregation
SELECT 
  ARRAY_UNIQUE(ARRAY_FLATTEN(tags)) as all_unique_tags
FROM products
```

### Math Functions
```bql
-- Basic math
SELECT 
  ABS(profit_loss) as absolute_value,
  ROUND(price, 2) as rounded_price,
  CEIL(rating) as rating_ceiling,
  FLOOR(discount) as discount_floor
FROM products

-- Advanced math
SELECT 
  SQRT(area) as side_length,
  POWER(base, exponent) as result,
  LOG(value) as logarithm
FROM calculations
```

### Conditional Functions
```bql
-- CASE expressions
SELECT 
  name,
  CASE 
    WHEN age < 18 THEN "minor"
    WHEN age < 65 THEN "adult"
    ELSE "senior"
  END as age_category
FROM users

-- COALESCE for null handling
SELECT 
  name,
  COALESCE(nickname, name) as display_name,
  COALESCE(phone, email, "no contact") as contact
FROM users
```

## Operators

### Comparison Operators
```bql
=    -- Equal
!=   -- Not equal
<    -- Less than
>    -- Greater than
<=   -- Less than or equal
>=   -- Greater than or equal
<=>  -- NULL-safe equal
```

### Logical Operators
```bql
AND  -- Logical AND
OR   -- Logical OR
NOT  -- Logical NOT
```

### Pattern Matching
```bql
LIKE      -- Pattern matching with % and _
NOT LIKE  -- Negated pattern matching
REGEX     -- Regular expression matching
IN        -- Value in list/subquery
NOT IN    -- Value not in list/subquery
```

### Range Operators
```bql
BETWEEN   -- Value between two bounds
EXISTS    -- Check if subquery returns results
IS NULL   -- Check for null value
IS NOT NULL -- Check for non-null value
```

### Array Operators
```bql
@>   -- Array contains
<@   -- Array is contained by
&&   -- Array overlap
||   -- Array concatenation
```

## Transactions

### Basic Transactions
```bql
-- Start transaction
BEGIN TRANSACTION

-- Perform operations
INSERT INTO orders VALUES { user_id: "123", total: 99.99 }
UPDATE users SET last_order = NOW() WHERE _id = "123"

-- Commit or rollback
COMMIT
-- OR
ROLLBACK
```

### Transaction Isolation
```bql
-- Set isolation level
BEGIN TRANSACTION ISOLATION LEVEL READ_COMMITTED
BEGIN TRANSACTION ISOLATION LEVEL SERIALIZABLE
```

### Savepoints
```bql
BEGIN TRANSACTION

INSERT INTO products VALUES { name: "Product A", price: 29.99 }
SAVEPOINT sp1

INSERT INTO products VALUES { name: "Product B", price: 39.99 }
SAVEPOINT sp2

-- Rollback to savepoint
ROLLBACK TO sp1

COMMIT
```

## Advanced Features

### Window Functions
```bql
-- Ranking functions
SELECT 
  name,
  salary,
  ROW_NUMBER() OVER (ORDER BY salary DESC) as rank,
  DENSE_RANK() OVER (PARTITION BY department ORDER BY salary DESC) as dept_rank
FROM employees

-- Aggregate window functions
SELECT 
  date,
  revenue,
  SUM(revenue) OVER (ORDER BY date ROWS BETWEEN 6 PRECEDING AND CURRENT ROW) as moving_7day_sum,
  AVG(revenue) OVER (ORDER BY date ROWS BETWEEN 29 PRECEDING AND CURRENT ROW) as moving_30day_avg
FROM daily_sales
```

### Common Table Expressions (CTE)
```bql
-- Recursive CTE for hierarchical data
WITH RECURSIVE employee_hierarchy AS (
  -- Base case: top-level managers
  SELECT _id, name, manager_id, 0 as level
  FROM employees 
  WHERE manager_id IS NULL
  
  UNION ALL
  
  -- Recursive case: employees with managers
  SELECT e._id, e.name, e.manager_id, eh.level + 1
  FROM employees e
  JOIN employee_hierarchy eh ON e.manager_id = eh._id
)
SELECT * FROM employee_hierarchy
ORDER BY level, name
```

### JSON Operations
```bql
-- JSON path operations
SELECT 
  profile->"address"->>"city" as city,
  profile#>"{preferences,0}" as first_preference
FROM users

-- JSON aggregation
SELECT JSON_AGG(
  JSON_BUILD_OBJECT(
    'name', name,
    'email', email,
    'age', age
  )
) as users_json
FROM users
WHERE active = true
```

This comprehensive reference covers all major BQL features. For more examples and tutorials, see the [Examples Guide](examples.md).