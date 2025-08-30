use crate::storage::{BermudaDB, Document, DocumentId};
use crate::bql::{BQLQuery, BQLResult};
use axum::{
    extract::{Extension, Path, Query},
    http::StatusCode,
    response::Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, Map};
use std::collections::HashMap;
use std::sync::Arc;
use tracing::{error, info, warn};

// Request/Response types
#[derive(Serialize, Deserialize)]
pub struct CreateCollectionRequest {
    pub name: String,
    pub options: Option<CollectionOptions>,
}

#[derive(Serialize, Deserialize)]
pub struct CollectionOptions {
    pub capped: Option<bool>,
    pub max_size: Option<u64>,
    pub max_documents: Option<u64>,
}

#[derive(Serialize, Deserialize)]
pub struct CreateIndexRequest {
    pub name: String,
    pub fields: Vec<String>,
    pub unique: Option<bool>,
    pub sparse: Option<bool>,
}

#[derive(Serialize, Deserialize)]
pub struct BQLRequest {
    pub query: String,
    pub parameters: Option<HashMap<String, Value>>,
}

#[derive(Serialize, Deserialize)]
pub struct BulkOperation {
    pub operation: String, // "insert", "update", "delete"
    pub document: Option<Value>,
    pub filter: Option<Map<String, Value>>,
    pub id: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct BulkRequest {
    pub operations: Vec<BulkOperation>,
}

#[derive(Serialize, Deserialize)]
pub struct QueryParams {
    pub limit: Option<u64>,
    pub skip: Option<u64>,
    pub sort: Option<String>,
    pub filter: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub collections: u64,
    pub total_documents: u64,
}

#[derive(Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error: String,
    pub code: String,
    pub details: Option<String>,
}

// Collection handlers
pub async fn list_collections(
    Extension(db): Extension<Arc<BermudaDB>>,
) -> Result<Json<Vec<String>>, StatusCode> {
    match db.list_collections().await {
        Ok(collections) => Ok(Json(collections)),
        Err(e) => {
            error!("Failed to list collections: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn create_collection(
    Extension(db): Extension<Arc<BermudaDB>>,
    Json(request): Json<CreateCollectionRequest>,
) -> Result<Json<Value>, StatusCode> {
    match db.create_collection(&request.name).await {
        Ok(_) => {
            info!("Created collection: {}", request.name);
            Ok(Json(serde_json::json!({
                "message": "Collection created successfully",
                "name": request.name
            })))
        }
        Err(e) => {
            error!("Failed to create collection '{}': {}", request.name, e);
            Err(StatusCode::BAD_REQUEST)
        }
    }
}

pub async fn get_collection_info(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(name): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(collection) = db.get_collection(&name) {
        let stats = collection.get_stats();
        Ok(Json(serde_json::json!({
            "name": name,
            "document_count": stats.document_count,
            "total_size_bytes": stats.total_size_bytes,
            "avg_document_size": stats.avg_document_size,
            "indexes": collection.list_indexes()
        })))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

pub async fn drop_collection(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(name): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    match db.drop_collection(&name).await {
        Ok(true) => {
            info!("Dropped collection: {}", name);
            Ok(Json(serde_json::json!({
                "message": "Collection dropped successfully",
                "name": name
            })))
        }
        Ok(false) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            error!("Failed to drop collection '{}': {}", name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

// Document handlers
pub async fn find_documents(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(collection_name): Path<String>,
    Query(params): Query<QueryParams>,
) -> Result<Json<Vec<Document>>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let filter = if let Some(filter_str) = params.filter {
        serde_json::from_str::<Map<String, Value>>(&filter_str)
            .map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        Map::new()
    };
    
    match collection.find(&filter, params.limit).await {
        Ok(mut documents) => {
            if let Some(skip) = params.skip {
                let skip_usize = skip as usize;
                if skip_usize < documents.len() {
                    documents = documents.into_iter().skip(skip_usize).collect();
                } else {
                    documents.clear();
                }
            }
            
            Ok(Json(documents))
        }
        Err(e) => {
            error!("Failed to find documents in '{}': {}", collection_name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn insert_document(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(collection_name): Path<String>,
    Json(document): Json<Value>,
) -> Result<Json<Document>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let doc = Document::from_json(document)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    match collection.insert_one(doc).await {
        Ok(result) => {
            if let Some(inserted_doc) = collection.find_by_id(&result.document_id).await.unwrap_or(None) {
                Ok(Json(inserted_doc))
            } else {
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
        Err(e) => {
            error!("Failed to insert document in '{}': {}", collection_name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn get_document(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path((collection_name, document_id)): Path<(String, String)>,
) -> Result<Json<Document>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let doc_id = DocumentId::from_string(&document_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    match collection.find_by_id(&doc_id).await {
        Ok(Some(document)) => Ok(Json(document)),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            error!("Failed to get document {} in '{}': {}", document_id, collection_name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn update_document(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path((collection_name, document_id)): Path<(String, String)>,
    Json(updates): Json<Map<String, Value>>,
) -> Result<Json<Value>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let doc_id = DocumentId::from_string(&document_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let mut filter = Map::new();
    filter.insert("_id".to_string(), Value::String(doc_id.to_string()));
    
    match collection.update_one(&filter, &updates).await {
        Ok(result) => Ok(Json(serde_json::json!({
            "matched_count": result.matched_count,
            "modified_count": result.modified_count
        }))),
        Err(e) => {
            error!("Failed to update document {} in '{}': {}", document_id, collection_name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn delete_document(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path((collection_name, document_id)): Path<(String, String)>,
) -> Result<Json<Value>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let doc_id = DocumentId::from_string(&document_id)
        .map_err(|_| StatusCode::BAD_REQUEST)?;
    
    let mut filter = Map::new();
    filter.insert("_id".to_string(), Value::String(doc_id.to_string()));
    
    match collection.delete_one(&filter).await {
        Ok(result) => Ok(Json(serde_json::json!({
            "deleted_count": result.deleted_count
        }))),
        Err(e) => {
            error!("Failed to delete document {} in '{}': {}", document_id, collection_name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

// Bulk operations
pub async fn bulk_operations(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(collection_name): Path<String>,
    Json(request): Json<BulkRequest>,
) -> Result<Json<Value>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    let mut inserted = 0;
    let mut updated = 0;
    let mut deleted = 0;
    let mut errors = Vec::new();
    
    for (index, operation) in request.operations.into_iter().enumerate() {
        match operation.operation.as_str() {
            "insert" => {
                if let Some(doc_value) = operation.document {
                    match Document::from_json(doc_value) {
                        Ok(doc) => {
                            match collection.insert_one(doc).await {
                                Ok(_) => inserted += 1,
                                Err(e) => errors.push(format!("Operation {}: {}", index, e)),
                            }
                        }
                        Err(e) => errors.push(format!("Operation {}: Invalid document: {}", index, e)),
                    }
                } else {
                    errors.push(format!("Operation {}: Missing document for insert", index));
                }
            }
            "update" => {
                if let (Some(filter), Some(doc_value)) = (operation.filter, operation.document) {
                    if let Ok(updates) = serde_json::from_value::<Map<String, Value>>(doc_value) {
                        match collection.update_many(&filter, &updates).await {
                            Ok(result) => updated += result.modified_count,
                            Err(e) => errors.push(format!("Operation {}: {}", index, e)),
                        }
                    } else {
                        errors.push(format!("Operation {}: Invalid update document", index));
                    }
                } else {
                    errors.push(format!("Operation {}: Missing filter or document for update", index));
                }
            }
            "delete" => {
                if let Some(filter) = operation.filter {
                    match collection.delete_many(&filter).await {
                        Ok(result) => deleted += result.deleted_count,
                        Err(e) => errors.push(format!("Operation {}: {}", index, e)),
                    }
                } else {
                    errors.push(format!("Operation {}: Missing filter for delete", index));
                }
            }
            _ => {
                errors.push(format!("Operation {}: Unknown operation '{}'", index, operation.operation));
            }
        }
    }
    
    Ok(Json(serde_json::json!({
        "inserted": inserted,
        "updated": updated,
        "deleted": deleted,
        "errors": errors
    })))
}

// Index handlers
pub async fn list_indexes(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(collection_name): Path<String>,
) -> Result<Json<Vec<String>>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    Ok(Json(collection.list_indexes()))
}

pub async fn create_index(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(collection_name): Path<String>,
    Json(request): Json<CreateIndexRequest>,
) -> Result<Json<Value>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    // For simplicity, create index on the first field only
    if let Some(field) = request.fields.first() {
        match collection.create_index(field).await {
            Ok(_) => {
                info!("Created index '{}' on collection '{}'", request.name, collection_name);
                Ok(Json(serde_json::json!({
                    "message": "Index created successfully",
                    "name": request.name,
                    "field": field
                })))
            }
            Err(e) => {
                error!("Failed to create index '{}' on '{}': {}", request.name, collection_name, e);
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

pub async fn drop_index(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path((collection_name, index_name)): Path<(String, String)>,
) -> Result<Json<Value>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    match collection.drop_index(&index_name).await {
        Ok(true) => {
            info!("Dropped index '{}' from collection '{}'", index_name, collection_name);
            Ok(Json(serde_json::json!({
                "message": "Index dropped successfully",
                "name": index_name
            })))
        }
        Ok(false) => Err(StatusCode::NOT_FOUND),
        Err(e) => {
            error!("Failed to drop index '{}' from '{}': {}", index_name, collection_name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

// BQL query handlers
pub async fn execute_bql(
    Extension(db): Extension<Arc<BermudaDB>>,
    Json(request): Json<BQLRequest>,
) -> Result<Json<BQLResult>, StatusCode> {
    match BQLQuery::new(&request.query) {
        Ok(mut query) => {
            if let Err(e) = query.optimize() {
                warn!("Query optimization failed: {}", e);
            }
            
            match query.execute(&db).await {
                Ok(result) => {
                    info!("Executed BQL query successfully: {} documents returned", result.documents.len());
                    Ok(Json(result))
                }
                Err(e) => {
                    error!("BQL query execution failed: {}", e);
                    Err(StatusCode::BAD_REQUEST)
                }
            }
        }
        Err(e) => {
            error!("BQL query parsing failed: {}", e);
            Err(StatusCode::BAD_REQUEST)
        }
    }
}

pub async fn explain_bql(
    Extension(db): Extension<Arc<BermudaDB>>,
    Json(request): Json<BQLRequest>,
) -> Result<Json<Value>, StatusCode> {
    match BQLQuery::new(&request.query) {
        Ok(query) => {
            Ok(Json(serde_json::json!({
                "query": request.query,
                "parsed": format!("{:?}", query.statement),
                "estimated_cost": "low",
                "indexes_used": [],
                "execution_plan": "Sequential scan"
            })))
        }
        Err(e) => {
            error!("BQL query parsing failed: {}", e);
            Err(StatusCode::BAD_REQUEST)
        }
    }
}

// Aggregation
pub async fn aggregate(
    Extension(db): Extension<Arc<BermudaDB>>,
    Path(collection_name): Path<String>,
    Json(pipeline): Json<Vec<Value>>,
) -> Result<Json<Vec<Document>>, StatusCode> {
    let collection = db.get_collection(&collection_name)
        .ok_or(StatusCode::NOT_FOUND)?;
    
    // Simple aggregation implementation
    match collection.find(&Map::new(), None).await {
        Ok(documents) => Ok(Json(documents)),
        Err(e) => {
            error!("Aggregation failed in '{}': {}", collection_name, e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

// Database operations
pub async fn database_stats(
    Extension(db): Extension<Arc<BermudaDB>>,
) -> Result<Json<Value>, StatusCode> {
    let stats = db.get_stats();
    
    Ok(Json(serde_json::json!({
        "total_collections": stats.total_collections,
        "total_documents": stats.total_documents,
        "total_size_bytes": stats.total_size_bytes,
        "uptime_seconds": stats.uptime_seconds,
        "operations_per_second": stats.operations_per_second,
        "cache_hit_ratio": stats.cache_hit_ratio
    })))
}

pub async fn health_check(
    Extension(db): Extension<Arc<BermudaDB>>,
) -> Result<Json<HealthResponse>, StatusCode> {
    let stats = db.get_stats();
    let is_healthy = db.is_healthy().await;
    
    Ok(Json(HealthResponse {
        status: if is_healthy { "healthy".to_string() } else { "unhealthy".to_string() },
        version: "1.0.0".to_string(),
        uptime_seconds: stats.uptime_seconds,
        collections: stats.total_collections,
        total_documents: stats.total_documents,
    }))
}

pub async fn compact_database(
    Extension(db): Extension<Arc<BermudaDB>>,
) -> Result<Json<Value>, StatusCode> {
    match db.compact().await {
        Ok(_) => {
            info!("Database compaction completed successfully");
            Ok(Json(serde_json::json!({
                "message": "Database compaction completed successfully"
            })))
        }
        Err(e) => {
            error!("Database compaction failed: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

pub async fn backup_database(
    Extension(db): Extension<Arc<BermudaDB>>,
    Json(request): Json<HashMap<String, String>>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(backup_path) = request.get("path") {
        match db.backup(backup_path).await {
            Ok(_) => {
                info!("Database backup completed successfully to {}", backup_path);
                Ok(Json(serde_json::json!({
                    "message": "Database backup completed successfully",
                    "path": backup_path
                })))
            }
            Err(e) => {
                error!("Database backup failed: {}", e);
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    } else {
        Err(StatusCode::BAD_REQUEST)
    }
}

// Administrative handlers
pub async fn shutdown_server() -> Json<Value> {
    info!("Server shutdown requested via API");
    // In a real implementation, this would trigger graceful shutdown
    Json(serde_json::json!({
        "message": "Server shutdown initiated"
    }))
}

pub async fn get_config() -> Json<Value> {
    Json(serde_json::json!({
        "version": "1.0.0",
        "features": ["bql", "indexes", "compression", "transactions"],
        "limits": {
            "max_document_size": "16MB",
            "max_collection_name_length": 64,
            "max_field_name_length": 255
        }
    }))
}

pub async fn get_metrics(
    Extension(db): Extension<Arc<BermudaDB>>,
) -> Result<Json<Value>, StatusCode> {
    let stats = db.get_stats();
    
    Ok(Json(serde_json::json!({
        "database": {
            "collections": stats.total_collections,
            "documents": stats.total_documents,
            "size_bytes": stats.total_size_bytes,
            "operations_per_second": stats.operations_per_second,
            "cache_hit_ratio": stats.cache_hit_ratio,
            "uptime_seconds": stats.uptime_seconds
        },
        "system": {
            "memory_usage": "N/A",
            "cpu_usage": "N/A",
            "disk_usage": "N/A"
        }
    })))
}