# Bermuda DB REST API Reference

The Bermuda DB REST API provides comprehensive access to all database operations through HTTP endpoints. The API follows RESTful principles and returns JSON responses.

## Base URL

```
http://localhost:8080/api
```

## Authentication

All API requests require authentication using JWT tokens in the Authorization header:

```http
Authorization: Bearer <jwt_token>
```

### Get Authentication Token

```http
POST /api/auth/login
Content-Type: application/json

{
  "username": "admin",
  "password": "your_password"
}
```

**Response:**
```json
{
  "token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "expires_in": 3600,
  "user": {
    "username": "admin",
    "role": "administrator"
  }
}
```

## Collections

### List Collections

```http
GET /api/collections
```

**Response:**
```json
{
  "collections": [
    {
      "name": "users",
      "document_count": 1250,
      "size_bytes": 2048576,
      "indexes": ["email", "created_at"],
      "created_at": "2023-01-15T10:30:00Z"
    }
  ]
}
```

### Create Collection

```http
POST /api/collections
Content-Type: application/json

{
  "name": "products",
  "schema": {
    "name": "TEXT REQUIRED",
    "price": "DECIMAL INDEXED",
    "category": "TEXT DEFAULT 'uncategorized'"
  },
  "options": {
    "max_size": "10GB",
    "compression": "lz4"
  }
}
```

**Response:**
```json
{
  "name": "products",
  "created": true,
  "message": "Collection created successfully"
}
```

### Get Collection Info

```http
GET /api/collections/{collection_name}
```

**Response:**
```json
{
  "name": "users",
  "document_count": 1250,
  "size_bytes": 2048576,
  "indexes": [
    {
      "name": "email",
      "type": "unique",
      "fields": ["email"]
    }
  ],
  "schema": {
    "name": "TEXT",
    "email": "TEXT UNIQUE",
    "created_at": "TIMESTAMP DEFAULT NOW()"
  },
  "stats": {
    "avg_document_size": 1639,
    "storage_efficiency": 0.87
  }
}
```

### Drop Collection

```http
DELETE /api/collections/{collection_name}
```

**Response:**
```json
{
  "dropped": true,
  "message": "Collection 'temp_data' dropped successfully"
}
```

## Documents

### Insert Document

```http
POST /api/collections/{collection_name}/documents
Content-Type: application/json

{
  "name": "John Doe",
  "email": "john@example.com",
  "age": 30,
  "profile": {
    "bio": "Software engineer",
    "preferences": ["technology", "music"]
  }
}
```

**Response:**
```json
{
  "inserted": true,
  "document_id": "507f1f77bcf86cd799439011",
  "message": "Document inserted successfully"
}
```

### Insert Multiple Documents

```http
POST /api/collections/{collection_name}/documents/bulk
Content-Type: application/json

{
  "documents": [
    {
      "name": "Alice Smith",
      "email": "alice@example.com",
      "age": 25
    },
    {
      "name": "Bob Johnson",
      "email": "bob@example.com", 
      "age": 32
    }
  ]
}
```

**Response:**
```json
{
  "inserted_count": 2,
  "document_ids": [
    "507f1f77bcf86cd799439012",
    "507f1f77bcf86cd799439013"
  ],
  "errors": []
}
```

### Get Document by ID

```http
GET /api/collections/{collection_name}/documents/{document_id}
```

**Response:**
```json
{
  "_id": "507f1f77bcf86cd799439011",
  "name": "John Doe",
  "email": "john@example.com",
  "age": 30,
  "profile": {
    "bio": "Software engineer",
    "preferences": ["technology", "music"]
  },
  "created_at": "2023-01-15T10:30:00Z",
  "updated_at": "2023-01-15T10:30:00Z",
  "version": 1
}
```

### Update Document

```http
PUT /api/collections/{collection_name}/documents/{document_id}
Content-Type: application/json

{
  "age": 31,
  "profile.bio": "Senior software engineer",
  "updated_at": "2023-06-15T14:22:00Z"
}
```

**Response:**
```json
{
  "updated": true,
  "matched_count": 1,
  "modified_count": 1,
  "document_id": "507f1f77bcf86cd799439011"
}
```

### Delete Document

```http
DELETE /api/collections/{collection_name}/documents/{document_id}
```

**Response:**
```json
{
  "deleted": true,
  "deleted_count": 1,
  "document_id": "507f1f77bcf86cd799439011"
}
```

### Find Documents

```http
GET /api/collections/{collection_name}/documents?query={query}&limit={limit}&offset={offset}&sort={sort}
```

**Query Parameters:**
- `query`: URL-encoded JSON query (optional)
- `limit`: Maximum documents to return (default: 100)
- `offset`: Number of documents to skip (default: 0)
- `sort`: Sort specification as JSON (optional)
- `fields`: Comma-separated list of fields to return (optional)

**Example:**
```http
GET /api/collections/users/documents?query={"age":{"$gt":25}}&limit=10&sort={"created_at":-1}
```

**Response:**
```json
{
  "documents": [
    {
      "_id": "507f1f77bcf86cd799439011",
      "name": "John Doe",
      "email": "john@example.com",
      "age": 30
    }
  ],
  "total_count": 847,
  "limit": 10,
  "offset": 0,
  "has_more": true
}
```

## BQL Queries

### Execute BQL Query

```http
POST /api/query
Content-Type: application/json

{
  "query": "SELECT name, email, age FROM users WHERE age > 25 ORDER BY created_at DESC LIMIT 10",
  "parameters": {}
}
```

**Response:**
```json
{
  "results": [
    {
      "name": "John Doe",
      "email": "john@example.com", 
      "age": 30
    }
  ],
  "execution_time_ms": 45,
  "rows_examined": 1250,
  "rows_returned": 10,
  "index_used": "age_idx",
  "query_plan": {
    "type": "index_scan",
    "index": "age_idx",
    "estimated_cost": 12.5
  }
}
```

### Execute BQL with Parameters

```http
POST /api/query
Content-Type: application/json

{
  "query": "SELECT * FROM orders WHERE user_id = $1 AND total > $2",
  "parameters": {
    "1": "507f1f77bcf86cd799439011",
    "2": 100.00
  }
}
```

### Explain Query

```http
POST /api/query/explain
Content-Type: application/json

{
  "query": "SELECT name FROM users WHERE age > 25 AND status = 'active'"
}
```

**Response:**
```json
{
  "query_plan": {
    "type": "index_scan",
    "index": "age_status_idx",
    "estimated_cost": 15.2,
    "estimated_rows": 245,
    "filter_conditions": [
      "age > 25",
      "status = 'active'"
    ]
  },
  "execution_stats": {
    "planning_time_ms": 2,
    "estimated_execution_time_ms": 8
  }
}
```

## Indexes

### List Indexes

```http
GET /api/collections/{collection_name}/indexes
```

**Response:**
```json
{
  "indexes": [
    {
      "name": "email_idx",
      "type": "unique",
      "fields": ["email"],
      "size_bytes": 45672,
      "usage_stats": {
        "queries_used": 1247,
        "last_used": "2023-06-15T14:22:00Z"
      }
    }
  ]
}
```

### Create Index

```http
POST /api/collections/{collection_name}/indexes
Content-Type: application/json

{
  "name": "age_status_idx",
  "fields": ["age", "status"],
  "type": "btree",
  "unique": false,
  "sparse": false,
  "options": {
    "partial_filter": "status != 'inactive'"
  }
}
```

**Response:**
```json
{
  "created": true,
  "index_name": "age_status_idx",
  "build_time_ms": 234,
  "message": "Index created successfully"
}
```

### Drop Index

```http
DELETE /api/collections/{collection_name}/indexes/{index_name}
```

**Response:**
```json
{
  "dropped": true,
  "index_name": "old_index",
  "freed_bytes": 1024576
}
```

## Aggregation

### Run Aggregation Pipeline

```http
POST /api/collections/{collection_name}/aggregate
Content-Type: application/json

{
  "pipeline": [
    {
      "$match": {
        "status": "active"
      }
    },
    {
      "$group": {
        "_id": "$department",
        "avg_salary": {"$avg": "$salary"},
        "count": {"$sum": 1}
      }
    },
    {
      "$sort": {
        "avg_salary": -1
      }
    }
  ]
}
```

**Response:**
```json
{
  "results": [
    {
      "_id": "engineering",
      "avg_salary": 95000,
      "count": 25
    }
  ],
  "execution_time_ms": 127,
  "stages_executed": 3,
  "documents_examined": 1250
}
```

## Administration

### Database Statistics

```http
GET /api/admin/stats
```

**Response:**
```json
{
  "database": {
    "total_collections": 12,
    "total_documents": 15247,
    "total_size_bytes": 52428800,
    "uptime_seconds": 86400
  },
  "performance": {
    "queries_per_second": 150.5,
    "average_query_time_ms": 12.3,
    "cache_hit_ratio": 0.89
  },
  "memory": {
    "used_bytes": 134217728,
    "available_bytes": 1073741824,
    "buffer_pool_usage": 0.67
  },
  "storage": {
    "data_size_bytes": 45097156,
    "index_size_bytes": 7331644,
    "compression_ratio": 0.73
  }
}
```

### Health Check

```http
GET /health
```

**Response:**
```json
{
  "status": "healthy",
  "version": "1.0.0",
  "uptime_seconds": 86400,
  "components": {
    "storage_engine": "healthy",
    "query_engine": "healthy",
    "index_manager": "healthy",
    "backup_system": "healthy"
  },
  "timestamp": "2023-06-15T14:22:00Z"
}
```

### Server Information

```http
GET /api/admin/info
```

**Response:**
```json
{
  "version": "1.0.0",
  "build_info": {
    "rust_version": "1.70.0",
    "build_date": "2023-06-01T12:00:00Z",
    "git_commit": "a1b2c3d4"
  },
  "runtime": {
    "tokio_version": "1.28.0",
    "thread_count": 8,
    "async_tasks": 45
  },
  "configuration": {
    "data_directory": "/var/lib/bermuda-db",
    "log_level": "info",
    "max_connections": 1000
  }
}
```

## User Management

### List Users

```http
GET /api/admin/users
```

**Response:**
```json
{
  "users": [
    {
      "username": "admin",
      "role": "administrator",
      "created_at": "2023-01-01T00:00:00Z",
      "last_login": "2023-06-15T14:22:00Z",
      "active": true
    }
  ]
}
```

### Create User

```http
POST /api/admin/users
Content-Type: application/json

{
  "username": "analyst",
  "password": "secure_password_123",
  "role": "read_only",
  "permissions": [
    "collections.read",
    "documents.read"
  ]
}
```

**Response:**
```json
{
  "created": true,
  "username": "analyst",
  "message": "User created successfully"
}
```

### Update User

```http
PUT /api/admin/users/{username}
Content-Type: application/json

{
  "role": "read_write",
  "permissions": [
    "collections.read",
    "collections.write",
    "documents.read",
    "documents.write"
  ]
}
```

### Delete User

```http
DELETE /api/admin/users/{username}
```

## Backup and Restore

### Create Backup

```http
POST /api/admin/backup
Content-Type: application/json

{
  "collections": ["users", "orders"],
  "include_indexes": true,
  "compression": true,
  "destination": "s3://backup-bucket/bermuda-db/"
}
```

**Response:**
```json
{
  "backup_id": "backup_20230615_142200",
  "status": "started",
  "estimated_size_bytes": 52428800,
  "collections": ["users", "orders"]
}
```

### List Backups

```http
GET /api/admin/backups
```

**Response:**
```json
{
  "backups": [
    {
      "backup_id": "backup_20230615_142200",
      "created_at": "2023-06-15T14:22:00Z",
      "size_bytes": 45097156,
      "collections": ["users", "orders"],
      "status": "completed"
    }
  ]
}
```

### Restore Backup

```http
POST /api/admin/restore
Content-Type: application/json

{
  "backup_id": "backup_20230615_142200",
  "collections": ["users"],
  "drop_existing": true
}
```

## Error Responses

All API endpoints return appropriate HTTP status codes and error details:

### 400 Bad Request
```json
{
  "error": "validation_error",
  "message": "Invalid BQL syntax",
  "details": {
    "line": 1,
    "column": 15,
    "expected": "FROM clause"
  }
}
```

### 401 Unauthorized
```json
{
  "error": "authentication_required",
  "message": "Valid JWT token required"
}
```

### 403 Forbidden
```json
{
  "error": "insufficient_permissions",
  "message": "User does not have permission to perform this action",
  "required_permission": "collections.write"
}
```

### 404 Not Found
```json
{
  "error": "resource_not_found",
  "message": "Collection 'nonexistent' not found"
}
```

### 409 Conflict
```json
{
  "error": "constraint_violation",
  "message": "Unique constraint violation on field 'email'",
  "details": {
    "field": "email",
    "value": "duplicate@example.com"
  }
}
```

### 500 Internal Server Error
```json
{
  "error": "internal_error",
  "message": "An unexpected error occurred",
  "request_id": "req_a1b2c3d4e5f6"
}
```

## Rate Limiting

API requests are rate limited based on user role:

- **Administrator**: 10,000 requests/minute
- **Read/Write**: 5,000 requests/minute  
- **Read Only**: 2,000 requests/minute

Rate limit headers are included in responses:

```http
X-RateLimit-Limit: 5000
X-RateLimit-Remaining: 4999
X-RateLimit-Reset: 1623456789
```

## WebSocket API

For real-time operations, connect to:

```
ws://localhost:8080/ws
```

### Subscribe to Collection Changes

```json
{
  "type": "subscribe",
  "collection": "users",
  "filter": {
    "status": "active"
  }
}
```

### Live Query Subscription

```json
{
  "type": "live_query",
  "query": "SELECT name, status FROM users WHERE age > 25",
  "refresh_interval": 5000
}
```

This comprehensive API reference covers all available endpoints and operations in Bermuda DB.