use super::ast::*;
use super::{BQLResult, BQLStats};
use crate::storage::{BermudaDB, Document, Collection, DocumentId};
use anyhow::{Result, anyhow};
use std::sync::Arc;
use std::time::Instant;
use serde_json::{Value, Map};
use std::collections::HashMap;

pub struct BQLExecutor {
    db: BermudaDB,
}

impl BQLExecutor {
    pub fn new(db: BermudaDB) -> Self {
        Self { db }
    }
    
    pub async fn execute(&self, statement: &BQLStatement) -> Result<BQLResult> {
        let start_time = Instant::now();
        let mut stats = BQLStats {
            documents_scanned: 0,
            documents_matched: 0,
            indexes_used: Vec::new(),
            memory_usage_bytes: 0,
            cache_hits: 0,
            cache_misses: 0,
        };
        
        let result = match statement {
            BQLStatement::Select { .. } => self.execute_select(statement, &mut stats).await?,
            BQLStatement::Insert { .. } => self.execute_insert(statement, &mut stats).await?,
            BQLStatement::Update { .. } => self.execute_update(statement, &mut stats).await?,
            BQLStatement::Delete { .. } => self.execute_delete(statement, &mut stats).await?,
            BQLStatement::CreateCollection { .. } => self.execute_create_collection(statement, &mut stats).await?,
            BQLStatement::CreateIndex { .. } => self.execute_create_index(statement, &mut stats).await?,
            BQLStatement::DropCollection { .. } => self.execute_drop_collection(statement, &mut stats).await?,
            BQLStatement::DropIndex { .. } => self.execute_drop_index(statement, &mut stats).await?,
            BQLStatement::Pipeline { .. } => self.execute_pipeline(statement, &mut stats).await?,
            _ => return Err(anyhow!("Statement not yet implemented")),
        };
        
        let execution_time = start_time.elapsed().as_millis() as u64;
        
        Ok(BQLResult {
            documents: result,
            affected_count: stats.documents_matched,
            execution_time_ms: execution_time,
            query_plan: None,
            stats,
        })
    }
    
    async fn execute_select(&self, statement: &BQLStatement, stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::Select {
            fields,
            from,
            where_clause,
            order_by,
            group_by,
            having,
            limit,
            skip,
            join,
        } = statement {
            
            let collection = self.db.get_collection(from)
                .ok_or_else(|| anyhow!("Collection '{}' not found", from))?;
            
            let filter = self.build_filter_from_where(where_clause)?;
            
            let mut documents = collection.find(&filter, None).await?;
            stats.documents_scanned = documents.len() as u64;
            
            if let Some(joins) = join {
                documents = self.execute_joins(documents, joins).await?;
            }
            
            if let Some(group_fields) = group_by {
                documents = self.execute_group_by(documents, group_fields, having)?;
            }
            
            if let Some(order_clauses) = order_by {
                self.execute_order_by(&mut documents, order_clauses)?;
            }
            
            if let Some(skip_count) = skip {
                let skip_usize = *skip_count as usize;
                if skip_usize < documents.len() {
                    documents = documents.into_iter().skip(skip_usize).collect();
                } else {
                    documents.clear();
                }
            }
            
            if let Some(limit_count) = limit {
                let limit_usize = *limit_count as usize;
                documents.truncate(limit_usize);
            }
            
            let projected = self.execute_projection(documents, fields)?;
            stats.documents_matched = projected.len() as u64;
            
            Ok(projected)
        } else {
            Err(anyhow!("Invalid SELECT statement"))
        }
    }
    
    async fn execute_insert(&self, statement: &BQLStatement, stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::Insert { into, values, .. } = statement {
            let collection = self.db.get_collection(into)
                .ok_or_else(|| anyhow!("Collection '{}' not found", into))?;
            
            let mut inserted_docs = Vec::new();
            
            for value_expr in values {
                let document_data = self.evaluate_expression_to_object(value_expr)?;
                let document = Document::from_json(Value::Object(document_data))?;
                
                collection.insert_one(document.clone()).await?;
                inserted_docs.push(document);
                stats.documents_matched += 1;
            }
            
            Ok(inserted_docs)
        } else {
            Err(anyhow!("Invalid INSERT statement"))
        }
    }
    
    async fn execute_update(&self, statement: &BQLStatement, stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::Update { table, set, where_clause, limit } = statement {
            let collection = self.db.get_collection(table)
                .ok_or_else(|| anyhow!("Collection '{}' not found", table))?;
            
            let filter = self.build_filter_from_where(where_clause)?;
            
            let mut update_doc = Map::new();
            for assignment in set {
                let value = self.evaluate_expression_to_value(&assignment.value)?;
                update_doc.insert(assignment.field.clone(), value);
            }
            
            if limit.is_some() && limit == &Some(1) {
                let result = collection.update_one(&filter, &update_doc).await?;
                stats.documents_matched = result.modified_count;
            } else {
                let result = collection.update_many(&filter, &update_doc).await?;
                stats.documents_matched = result.modified_count;
            }
            
            Ok(Vec::new())
        } else {
            Err(anyhow!("Invalid UPDATE statement"))
        }
    }
    
    async fn execute_delete(&self, statement: &BQLStatement, stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::Delete { from, where_clause, limit } = statement {
            let collection = self.db.get_collection(from)
                .ok_or_else(|| anyhow!("Collection '{}' not found", from))?;
            
            let filter = self.build_filter_from_where(where_clause)?;
            
            let result = if limit.is_some() && limit == &Some(1) {
                collection.delete_one(&filter).await?
            } else {
                collection.delete_many(&filter).await?
            };
            
            stats.documents_matched = result.deleted_count;
            
            Ok(Vec::new())
        } else {
            Err(anyhow!("Invalid DELETE statement"))
        }
    }
    
    async fn execute_create_collection(&self, statement: &BQLStatement, _stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::CreateCollection { name, .. } = statement {
            self.db.create_collection(name).await?;
            Ok(Vec::new())
        } else {
            Err(anyhow!("Invalid CREATE COLLECTION statement"))
        }
    }
    
    async fn execute_create_index(&self, statement: &BQLStatement, stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::CreateIndex { name: _, collection, fields, .. } = statement {
            let coll = self.db.get_collection(collection)
                .ok_or_else(|| anyhow!("Collection '{}' not found", collection))?;
            
            for field in fields {
                coll.create_index(&field.field).await?;
                stats.indexes_used.push(field.field.clone());
            }
            
            Ok(Vec::new())
        } else {
            Err(anyhow!("Invalid CREATE INDEX statement"))
        }
    }
    
    async fn execute_drop_collection(&self, statement: &BQLStatement, _stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::DropCollection { name, .. } = statement {
            self.db.drop_collection(name).await?;
            Ok(Vec::new())
        } else {
            Err(anyhow!("Invalid DROP COLLECTION statement"))
        }
    }
    
    async fn execute_drop_index(&self, statement: &BQLStatement, _stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::DropIndex { name, .. } = statement {
            for collection_name in self.db.list_collections().await {
                if let Some(collection) = self.db.get_collection(&collection_name) {
                    if collection.drop_index(name).await? {
                        break;
                    }
                }
            }
            Ok(Vec::new())
        } else {
            Err(anyhow!("Invalid DROP INDEX statement"))
        }
    }
    
    async fn execute_pipeline(&self, statement: &BQLStatement, stats: &mut BQLStats) -> Result<Vec<Document>> {
        if let BQLStatement::Pipeline { collection, stages } = statement {
            let coll = self.db.get_collection(collection)
                .ok_or_else(|| anyhow!("Collection '{}' not found", collection))?;
            
            let mut documents = coll.find(&Map::new(), None).await?;
            stats.documents_scanned = documents.len() as u64;
            
            for stage in stages {
                documents = self.execute_pipeline_stage(documents, stage).await?;
            }
            
            stats.documents_matched = documents.len() as u64;
            Ok(documents)
        } else {
            Err(anyhow!("Invalid PIPELINE statement"))
        }
    }
    
    async fn execute_pipeline_stage(&self, documents: Vec<Document>, stage: &PipelineStage) -> Result<Vec<Document>> {
        match stage {
            PipelineStage::Match { condition } => {
                let mut result = Vec::new();
                for doc in documents {
                    if self.evaluate_condition_on_document(&doc, condition)? {
                        result.push(doc);
                    }
                }
                Ok(result)
            }
            PipelineStage::Project { fields } => {
                let mut result = Vec::new();
                for doc in documents {
                    let mut new_data = Map::new();
                    
                    for (field_name, expr) in fields {
                        let value = self.evaluate_expression_on_document(&doc, expr)?;
                        new_data.insert(field_name.clone(), value);
                    }
                    
                    let new_doc = Document::from_json(Value::Object(new_data))?;
                    result.push(new_doc);
                }
                Ok(result)
            }
            PipelineStage::Limit { count } => {
                let limit = *count as usize;
                Ok(documents.into_iter().take(limit).collect())
            }
            PipelineStage::Skip { count } => {
                let skip = *count as usize;
                Ok(documents.into_iter().skip(skip).collect())
            }
            PipelineStage::Sort { order } => {
                let mut docs = documents;
                self.execute_order_by(&mut docs, order)?;
                Ok(docs)
            }
            _ => {
                Ok(documents)
            }
        }
    }
    
    fn build_filter_from_where(&self, where_clause: &Option<BQLExpression>) -> Result<Map<String, Value>> {
        if let Some(expr) = where_clause {
            self.expression_to_filter(expr)
        } else {
            Ok(Map::new())
        }
    }
    
    fn expression_to_filter(&self, expr: &BQLExpression) -> Result<Map<String, Value>> {
        match expr {
            BQLExpression::Operator { op, left, right } => {
                match op {
                    BQLOperation::Equal => {
                        if let (BQLExpression::Field(field), right_val) = (&**left, &**right) {
                            let value = self.evaluate_expression_to_value(right_val)?;
                            let mut filter = Map::new();
                            filter.insert(field.clone(), value);
                            Ok(filter)
                        } else {
                            Ok(Map::new())
                        }
                    }
                    BQLOperation::And => {
                        let left_filter = self.expression_to_filter(left)?;
                        let right_filter = self.expression_to_filter(right)?;
                        
                        let mut combined = left_filter;
                        for (key, value) in right_filter {
                            combined.insert(key, value);
                        }
                        Ok(combined)
                    }
                    _ => Ok(Map::new()),
                }
            }
            _ => Ok(Map::new()),
        }
    }
    
    fn evaluate_expression_to_value(&self, expr: &BQLExpression) -> Result<Value> {
        match expr {
            BQLExpression::Literal(val) => Ok(self.bql_value_to_json(val)),
            BQLExpression::Field(field) => Ok(Value::String(field.clone())),
            BQLExpression::Array(elements) => {
                let values: Result<Vec<Value>> = elements
                    .iter()
                    .map(|elem| self.evaluate_expression_to_value(elem))
                    .collect();
                Ok(Value::Array(values?))
            }
            BQLExpression::Object(fields) => {
                let mut map = Map::new();
                for (key, value_expr) in fields {
                    let value = self.evaluate_expression_to_value(value_expr)?;
                    map.insert(key.clone(), value);
                }
                Ok(Value::Object(map))
            }
            _ => Ok(Value::Null),
        }
    }
    
    fn evaluate_expression_to_object(&self, expr: &BQLExpression) -> Result<Map<String, Value>> {
        match self.evaluate_expression_to_value(expr)? {
            Value::Object(map) => Ok(map),
            _ => Err(anyhow!("Expression does not evaluate to an object")),
        }
    }
    
    fn bql_value_to_json(&self, value: &BQLValue) -> Value {
        match value {
            BQLValue::Null => Value::Null,
            BQLValue::Boolean(b) => Value::Bool(*b),
            BQLValue::Integer(i) => Value::Number((*i).into()),
            BQLValue::Float(f) => Value::Number(serde_json::Number::from_f64(*f).unwrap_or_else(|| 0.into())),
            BQLValue::String(s) => Value::String(s.clone()),
            BQLValue::Array(arr) => {
                Value::Array(arr.iter().map(|v| self.bql_value_to_json(v)).collect())
            }
            BQLValue::Object(fields) => {
                let mut map = Map::new();
                for (key, val) in fields {
                    map.insert(key.clone(), self.bql_value_to_json(val));
                }
                Value::Object(map)
            }
            BQLValue::Binary(_) => Value::String("binary_data".to_string()),
            BQLValue::Date(dt) => Value::String(dt.to_rfc3339()),
            BQLValue::ObjectId(id) => Value::String(id.clone()),
        }
    }
    
    fn evaluate_condition_on_document(&self, document: &Document, condition: &BQLExpression) -> Result<bool> {
        match condition {
            BQLExpression::Operator { op, left, right } => {
                match op {
                    BQLOperation::Equal => {
                        let left_val = self.evaluate_expression_on_document(document, left)?;
                        let right_val = self.evaluate_expression_on_document(document, right)?;
                        Ok(left_val == right_val)
                    }
                    BQLOperation::And => {
                        let left_result = self.evaluate_condition_on_document(document, left)?;
                        let right_result = self.evaluate_condition_on_document(document, right)?;
                        Ok(left_result && right_result)
                    }
                    BQLOperation::Or => {
                        let left_result = self.evaluate_condition_on_document(document, left)?;
                        let right_result = self.evaluate_condition_on_document(document, right)?;
                        Ok(left_result || right_result)
                    }
                    _ => Ok(true),
                }
            }
            _ => Ok(true),
        }
    }
    
    fn evaluate_expression_on_document(&self, document: &Document, expr: &BQLExpression) -> Result<Value> {
        match expr {
            BQLExpression::Field(field) => {
                Ok(document.get_field(field).cloned().unwrap_or(Value::Null))
            }
            BQLExpression::NestedField(path) => {
                let path_str = path.join(".");
                Ok(document.get_nested_field(&path_str).cloned().unwrap_or(Value::Null))
            }
            BQLExpression::Literal(val) => {
                Ok(self.bql_value_to_json(val))
            }
            _ => self.evaluate_expression_to_value(expr),
        }
    }
    
    async fn execute_joins(&self, _documents: Vec<Document>, _joins: &[Join]) -> Result<Vec<Document>> {
        Ok(Vec::new())
    }
    
    fn execute_group_by(&self, _documents: Vec<Document>, _group_fields: &[BQLExpression], _having: &Option<BQLExpression>) -> Result<Vec<Document>> {
        Ok(Vec::new())
    }
    
    fn execute_order_by(&self, documents: &mut Vec<Document>, order_clauses: &[OrderBy]) -> Result<()> {
        documents.sort_by(|a, b| {
            for order_clause in order_clauses {
                let a_val = self.evaluate_expression_on_document(a, &order_clause.expression).unwrap_or(Value::Null);
                let b_val = self.evaluate_expression_on_document(b, &order_clause.expression).unwrap_or(Value::Null);
                
                let cmp = match (&a_val, &b_val) {
                    (Value::Number(a_num), Value::Number(b_num)) => {
                        a_num.as_f64().partial_cmp(&b_num.as_f64()).unwrap_or(std::cmp::Ordering::Equal)
                    }
                    (Value::String(a_str), Value::String(b_str)) => a_str.cmp(b_str),
                    _ => std::cmp::Ordering::Equal,
                };
                
                let result = match order_clause.direction {
                    OrderDirection::Ascending => cmp,
                    OrderDirection::Descending => cmp.reverse(),
                };
                
                if result != std::cmp::Ordering::Equal {
                    return result;
                }
            }
            std::cmp::Ordering::Equal
        });
        
        Ok(())
    }
    
    fn execute_projection(&self, documents: Vec<Document>, fields: &[BQLExpression]) -> Result<Vec<Document>> {
        if fields.len() == 1 && matches!(fields[0], BQLExpression::Wildcard) {
            return Ok(documents);
        }
        
        let mut result = Vec::new();
        
        for doc in documents {
            let mut new_data = Map::new();
            
            for field_expr in fields {
                match field_expr {
                    BQLExpression::Field(field_name) => {
                        if let Some(value) = doc.get_field(field_name) {
                            new_data.insert(field_name.clone(), value.clone());
                        }
                    }
                    BQLExpression::NestedField(path) => {
                        let field_name = path.join(".");
                        if let Some(value) = doc.get_nested_field(&field_name) {
                            new_data.insert(path.last().unwrap().clone(), value.clone());
                        }
                    }
                    _ => {}
                }
            }
            
            if !new_data.is_empty() {
                new_data.insert("_id".to_string(), Value::String(doc.id.to_string()));
                let new_doc = Document::from_json(Value::Object(new_data))?;
                result.push(new_doc);
            }
        }
        
        Ok(result)
    }
}