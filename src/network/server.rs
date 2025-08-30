use crate::storage::BermudaDB;
use crate::BermudaConfig;
use super::handlers;
use super::middleware;
use super::websocket;
use anyhow::Result;
use axum::{
    extract::Extension,
    http::{header, Method, StatusCode},
    response::Html,
    routing::{delete, get, post, put},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::{info, warn};

pub struct BermudaServer {
    db: Arc<BermudaDB>,
    config: BermudaConfig,
    router: Router,
}

impl BermudaServer {
    pub async fn new(db: BermudaDB, config: BermudaConfig) -> Result<Self> {
        let db = Arc::new(db);
        
        let cors = CorsLayer::new()
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::PATCH])
            .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT])
            .allow_origin(Any);
        
        let middleware_stack = ServiceBuilder::new()
            .layer(TraceLayer::new_for_http())
            .layer(cors)
            .layer(Extension(db.clone()));
        
        let api_routes = Router::new()
            // Collection operations
            .route("/collections", get(handlers::list_collections))
            .route("/collections", post(handlers::create_collection))
            .route("/collections/:name", get(handlers::get_collection_info))
            .route("/collections/:name", delete(handlers::drop_collection))
            
            // Document operations
            .route("/collections/:name/documents", get(handlers::find_documents))
            .route("/collections/:name/documents", post(handlers::insert_document))
            .route("/collections/:name/documents/:id", get(handlers::get_document))
            .route("/collections/:name/documents/:id", put(handlers::update_document))
            .route("/collections/:name/documents/:id", delete(handlers::delete_document))
            
            // Bulk operations
            .route("/collections/:name/bulk", post(handlers::bulk_operations))
            
            // Index operations
            .route("/collections/:name/indexes", get(handlers::list_indexes))
            .route("/collections/:name/indexes", post(handlers::create_index))
            .route("/collections/:name/indexes/:index_name", delete(handlers::drop_index))
            
            // BQL query operations
            .route("/query", post(handlers::execute_bql))
            .route("/explain", post(handlers::explain_bql))
            
            // Aggregation pipelines
            .route("/collections/:name/aggregate", post(handlers::aggregate))
            
            // Database operations
            .route("/stats", get(handlers::database_stats))
            .route("/health", get(handlers::health_check))
            .route("/compact", post(handlers::compact_database))
            .route("/backup", post(handlers::backup_database))
            
            // Administrative operations
            .route("/admin/shutdown", post(handlers::shutdown_server))
            .route("/admin/config", get(handlers::get_config))
            .route("/admin/metrics", get(handlers::get_metrics))
            
            .layer(middleware_stack);
        
        // WebSocket for real-time updates
        let ws_route = Router::new()
            .route("/ws", get(websocket::websocket_handler));
        
        // Static files for web UI
        let ui_routes = Router::new()
            .route("/", get(serve_ui))
            .route("/ui/*path", get(serve_ui_assets))
            .fallback(serve_ui);
        
        let router = Router::new()
            .nest("/api/v1", api_routes)
            .nest("/", ws_route)
            .nest("/", ui_routes);
        
        Ok(Self {
            db,
            config,
            router,
        })
    }
    
    pub async fn run(self) -> Result<()> {
        let addr = SocketAddr::from(([0, 0, 0, 0], self.config.port));
        
        info!("🏖️  Bermuda DB Server starting on {}", addr);
        info!("🌐 API available at http://{}/api/v1", addr);
        info!("📊 Web UI available at http://{}", addr);
        info!("⚡ WebSocket endpoint at ws://{}/ws", addr);
        
        let listener = tokio::net::TcpListener::bind(addr).await?;
        
        axum::serve(listener, self.router)
            .with_graceful_shutdown(shutdown_signal())
            .await?;
        
        info!("🏖️  Bermuda DB Server shutting down gracefully");
        Ok(())
    }
}

async fn serve_ui() -> Html<&'static str> {
    Html(include_str!("../../ui/index.html"))
}

async fn serve_ui_assets(axum::extract::Path(path): axum::extract::Path<String>) -> Result<axum::response::Response, StatusCode> {
    // Serve static assets for the web UI
    match path.as_str() {
        "style.css" => {
            let css = include_str!("../../ui/style.css");
            Ok(axum::response::Response::builder()
                .header("content-type", "text/css")
                .body(css.into())
                .unwrap())
        }
        "script.js" => {
            let js = include_str!("../../ui/script.js");
            Ok(axum::response::Response::builder()
                .header("content-type", "text/javascript")
                .body(js.into())
                .unwrap())
        }
        _ => Err(StatusCode::NOT_FOUND),
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, shutting down gracefully...");
        },
        _ = terminate => {
            info!("Received SIGTERM, shutting down gracefully...");
        },
    }
}