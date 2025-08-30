use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Extension,
    },
    response::Response,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::broadcast;
use tracing::{error, info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WSMessage {
    pub id: Option<String>,
    pub msg_type: String,
    pub payload: Value,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WSResponse {
    pub id: Option<String>,
    pub msg_type: String,
    pub payload: Value,
    pub success: bool,
    pub error: Option<String>,
    pub timestamp: u64,
}

pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    Extension(db): Extension<Arc<crate::storage::BermudaDB>>,
) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, db))
}

async fn handle_socket(socket: WebSocket, db: Arc<crate::storage::BermudaDB>) {
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = broadcast::channel(100);
    
    info!("WebSocket connection established");
    
    // Send welcome message
    let welcome = WSResponse {
        id: None,
        msg_type: "welcome".to_string(),
        payload: serde_json::json!({
            "server": "Bermuda DB",
            "version": "1.0.0",
            "supported_operations": [
                "subscribe",
                "unsubscribe", 
                "query",
                "insert",
                "update",
                "delete",
                "stats"
            ]
        }),
        success: true,
        error: None,
        timestamp: chrono::Utc::now().timestamp() as u64,
    };
    
    if let Ok(msg) = serde_json::to_string(&welcome) {
        let _ = sender.send(Message::Text(msg)).await;
    }
    
    // Spawn task to handle outgoing messages
    let tx_clone = tx.clone();
    tokio::spawn(async move {
        while let Ok(response) = rx.recv().await {
            if let Ok(msg) = serde_json::to_string(&response) {
                if sender.send(Message::Text(msg)).await.is_err() {
                    break;
                }
            }
        }
    });
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                if let Err(e) = handle_text_message(&text, &db, &tx_clone).await {
                    error!("Error handling WebSocket message: {}", e);
                    
                    let error_response = WSResponse {
                        id: None,
                        msg_type: "error".to_string(),
                        payload: serde_json::json!({"message": e.to_string()}),
                        success: false,
                        error: Some(e.to_string()),
                        timestamp: chrono::Utc::now().timestamp() as u64,
                    };
                    
                    let _ = tx_clone.send(error_response);
                }
            }
            Ok(Message::Binary(_)) => {
                warn!("Received binary message, ignoring");
            }
            Ok(Message::Ping(ping)) => {
                // Respond to ping with pong
                let pong_response = WSResponse {
                    id: None,
                    msg_type: "pong".to_string(),
                    payload: serde_json::json!({"data": ping}),
                    success: true,
                    error: None,
                    timestamp: chrono::Utc::now().timestamp() as u64,
                };
                
                let _ = tx_clone.send(pong_response);
            }
            Ok(Message::Pong(_)) => {
                // Acknowledge pong
            }
            Ok(Message::Close(_)) => {
                info!("WebSocket connection closed by client");
                break;
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
        }
    }
    
    info!("WebSocket connection terminated");
}

async fn handle_text_message(
    text: &str,
    db: &Arc<crate::storage::BermudaDB>,
    tx: &broadcast::Sender<WSResponse>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let message: WSMessage = serde_json::from_str(text)?;
    
    let response = match message.msg_type.as_str() {
        "ping" => WSResponse {
            id: message.id.clone(),
            msg_type: "pong".to_string(),
            payload: serde_json::json!({"timestamp": chrono::Utc::now().timestamp()}),
            success: true,
            error: None,
            timestamp: chrono::Utc::now().timestamp() as u64,
        },
        
        "stats" => {
            let stats = db.get_stats();
            WSResponse {
                id: message.id.clone(),
                msg_type: "stats_response".to_string(),
                payload: serde_json::json!({
                    "total_collections": stats.total_collections,
                    "total_documents": stats.total_documents,
                    "total_size_bytes": stats.total_size_bytes,
                    "operations_per_second": stats.operations_per_second,
                    "cache_hit_ratio": stats.cache_hit_ratio,
                    "uptime_seconds": stats.uptime_seconds
                }),
                success: true,
                error: None,
                timestamp: chrono::Utc::now().timestamp() as u64,
            }
        }
        
        "list_collections" => {
            match db.list_collections().await {
                Ok(collections) => WSResponse {
                    id: message.id.clone(),
                    msg_type: "collections_response".to_string(),
                    payload: serde_json::json!({"collections": collections}),
                    success: true,
                    error: None,
                    timestamp: chrono::Utc::now().timestamp() as u64,
                },
                Err(e) => WSResponse {
                    id: message.id.clone(),
                    msg_type: "error".to_string(),
                    payload: serde_json::json!({"message": "Failed to list collections"}),
                    success: false,
                    error: Some(e.to_string()),
                    timestamp: chrono::Utc::now().timestamp() as u64,
                }
            }
        }
        
        "query" => {
            if let Some(collection_name) = message.payload.get("collection").and_then(|v| v.as_str()) {
                if let Some(collection) = db.get_collection(collection_name) {
                    let filter = message.payload.get("filter")
                        .and_then(|v| serde_json::from_value(v.clone()).ok())
                        .unwrap_or_else(|| serde_json::Map::new());
                    
                    let limit = message.payload.get("limit").and_then(|v| v.as_u64());
                    
                    match collection.find(&filter, limit).await {
                        Ok(documents) => WSResponse {
                            id: message.id.clone(),
                            msg_type: "query_response".to_string(),
                            payload: serde_json::json!({
                                "documents": documents,
                                "count": documents.len()
                            }),
                            success: true,
                            error: None,
                            timestamp: chrono::Utc::now().timestamp() as u64,
                        },
                        Err(e) => WSResponse {
                            id: message.id.clone(),
                            msg_type: "error".to_string(),
                            payload: serde_json::json!({"message": "Query failed"}),
                            success: false,
                            error: Some(e.to_string()),
                            timestamp: chrono::Utc::now().timestamp() as u64,
                        }
                    }
                } else {
                    WSResponse {
                        id: message.id.clone(),
                        msg_type: "error".to_string(),
                        payload: serde_json::json!({"message": "Collection not found"}),
                        success: false,
                        error: Some("Collection not found".to_string()),
                        timestamp: chrono::Utc::now().timestamp() as u64,
                    }
                }
            } else {
                WSResponse {
                    id: message.id.clone(),
                    msg_type: "error".to_string(),
                    payload: serde_json::json!({"message": "Missing collection name"}),
                    success: false,
                    error: Some("Missing collection name".to_string()),
                    timestamp: chrono::Utc::now().timestamp() as u64,
                }
            }
        }
        
        "subscribe" => {
            // For now, just acknowledge subscription
            // In a real implementation, this would set up change streams
            WSResponse {
                id: message.id.clone(),
                msg_type: "subscribed".to_string(),
                payload: serde_json::json!({
                    "collection": message.payload.get("collection"),
                    "filter": message.payload.get("filter")
                }),
                success: true,
                error: None,
                timestamp: chrono::Utc::now().timestamp() as u64,
            }
        }
        
        "unsubscribe" => {
            WSResponse {
                id: message.id.clone(),
                msg_type: "unsubscribed".to_string(),
                payload: serde_json::json!({}),
                success: true,
                error: None,
                timestamp: chrono::Utc::now().timestamp() as u64,
            }
        }
        
        _ => WSResponse {
            id: message.id.clone(),
            msg_type: "error".to_string(),
            payload: serde_json::json!({"message": format!("Unknown message type: {}", message.msg_type)}),
            success: false,
            error: Some("Unknown message type".to_string()),
            timestamp: chrono::Utc::now().timestamp() as u64,
        }
    };
    
    tx.send(response)?;
    Ok(())
}