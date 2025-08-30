pub mod parser;
pub mod lexer;
pub mod ast;
pub mod executor;
pub mod optimizer;

use crate::storage::{BermudaDB, Document, Collection};
use anyhow::Result;
use serde_json::Value;
use std::sync::Arc;

pub use parser::BQLParser;
pub use ast::{BQLStatement, BQLExpression, BQLOperation};
pub use executor::BQLExecutor;

#[derive(Debug, Clone)]
pub struct BQLQuery {
    pub statement: BQLStatement,
    pub optimized: bool,
}

#[derive(Debug, Clone)]
pub struct BQLResult {
    pub documents: Vec<Document>,
    pub affected_count: u64,
    pub execution_time_ms: u64,
    pub query_plan: Option<String>,
    pub stats: BQLStats,
}

#[derive(Debug, Clone)]
pub struct BQLStats {
    pub documents_scanned: u64,
    pub documents_matched: u64,
    pub indexes_used: Vec<String>,
    pub memory_usage_bytes: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
}

impl BQLQuery {
    pub fn new(bql_text: &str) -> Result<Self> {
        let parser = BQLParser::new();
        let statement = parser.parse(bql_text)?;
        
        Ok(Self {
            statement,
            optimized: false,
        })
    }

    pub fn optimize(&mut self) -> Result<()> {
        let optimizer = optimizer::QueryOptimizer::new();
        self.statement = optimizer.optimize(self.statement.clone())?;
        self.optimized = true;
        Ok(())
    }

    pub async fn execute(&self, db: &BermudaDB) -> Result<BQLResult> {
        let executor = BQLExecutor::new(db.clone());
        executor.execute(&self.statement).await
    }
}