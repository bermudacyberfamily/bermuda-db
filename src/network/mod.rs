pub mod server;
pub mod handlers;
pub mod middleware;
pub mod websocket;
pub mod auth;

use crate::storage::BermudaDB;
use crate::BermudaConfig;
use anyhow::Result;
use std::sync::Arc;

pub use server::BermudaServer;

pub async fn start_server(db: BermudaDB, config: BermudaConfig) -> Result<()> {
    let server = BermudaServer::new(db, config).await?;
    server.run().await
}