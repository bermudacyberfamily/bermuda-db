use super::ast::*;
use anyhow::Result;
use std::collections::{HashMap, HashSet};

pub struct QueryOptimizer {
    statistics: QueryStatistics,
}

#[derive(Debug, Clone)]
pub struct QueryStatistics {
    pub collection_sizes: HashMap<String, u64>,
    pub index_statistics: HashMap<String, IndexStatistics>,
    pub field_cardinalities: HashMap<String, u64>,
}

#[derive(Debug, Clone)]
pub struct IndexStatistics {
    pub selectivity: f64,
    pub size_bytes: u64,
    pub key_count: u64,
}

impl QueryOptimizer {
    pub fn new() -> Self {
        Self {
            statistics: QueryStatistics {
                collection_sizes: HashMap::new(),
                index_statistics: HashMap::new(),
                field_cardinalities: HashMap::new(),
            },
        }
    }
    
    pub fn optimize(&self, statement: BQLStatement) -> Result<BQLStatement> {
        match statement {
            BQLStatement::Select { .. } => self.optimize_select(statement),
            BQLStatement::Pipeline { .. } => self.optimize_pipeline(statement),
            _ => Ok(statement),
        }
    }
    
    fn optimize_select(&self, statement: BQLStatement) -> Result<BQLStatement> {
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
            
            let optimized_where = self.optimize_where_clause(where_clause)?;
            let optimized_order = self.optimize_order_by(order_by)?;
            let optimized_join = self.optimize_joins(join)?;
            
            Ok(BQLStatement::Select {
                fields,
                from,
                where_clause: optimized_where,
                order_by: optimized_order,
                group_by,
                having,
                limit,
                skip,
                join: optimized_join,
            })
        } else {
            Ok(statement)
        }
    }
    
    fn optimize_pipeline(&self, statement: BQLStatement) -> Result<BQLStatement> {
        if let BQLStatement::Pipeline { collection, stages } = statement {
            let optimized_stages = self.optimize_pipeline_stages(stages)?;
            
            Ok(BQLStatement::Pipeline {
                collection,
                stages: optimized_stages,
            })
        } else {
            Ok(statement)
        }
    }
    
    fn optimize_where_clause(&self, where_clause: Option<BQLExpression>) -> Result<Option<BQLExpression>> {
        if let Some(expr) = where_clause {
            let optimized = self.optimize_expression(expr)?;
            let simplified = self.simplify_expression(optimized)?;
            Ok(Some(simplified))
        } else {
            Ok(None)
        }
    }
    
    fn optimize_expression(&self, expr: BQLExpression) -> Result<BQLExpression> {
        match expr {
            BQLExpression::Operator { op, left, right } => {
                let left_opt = self.optimize_expression(*left)?;
                let right_opt = self.optimize_expression(*right)?;
                
                let result = BQLExpression::Operator {
                    op: op.clone(),
                    left: Box::new(left_opt),
                    right: Box::new(right_opt),
                };
                
                Ok(result)
            }
            BQLExpression::UnaryOperator { op, operand } => {
                let operand_opt = self.optimize_expression(*operand)?;
                Ok(BQLExpression::UnaryOperator {
                    op,
                    operand: Box::new(operand_opt),
                })
            }
            BQLExpression::Function { name, args } => {
                let optimized_args = args
                    .into_iter()
                    .map(|arg| self.optimize_expression(arg))
                    .collect::<Result<Vec<_>>>()?;
                
                Ok(BQLExpression::Function {
                    name,
                    args: optimized_args,
                })
            }
            BQLExpression::Array(elements) => {
                let optimized_elements = elements
                    .into_iter()
                    .map(|elem| self.optimize_expression(elem))
                    .collect::<Result<Vec<_>>>()?;
                
                Ok(BQLExpression::Array(optimized_elements))
            }
            BQLExpression::Object(fields) => {
                let optimized_fields = fields
                    .into_iter()
                    .map(|(key, value)| {
                        let optimized_value = self.optimize_expression(value)?;
                        Ok((key, optimized_value))
                    })
                    .collect::<Result<Vec<_>>>()?;
                
                Ok(BQLExpression::Object(optimized_fields))
            }
            BQLExpression::Case { conditions, else_clause } => {
                let optimized_conditions = conditions
                    .into_iter()
                    .map(|(cond, result)| {
                        let opt_cond = self.optimize_expression(cond)?;
                        let opt_result = self.optimize_expression(result)?;
                        Ok((opt_cond, opt_result))
                    })
                    .collect::<Result<Vec<_>>>()?;
                
                let optimized_else = if let Some(else_expr) = else_clause {
                    Some(Box::new(self.optimize_expression(*else_expr)?))
                } else {
                    None
                };
                
                Ok(BQLExpression::Case {
                    conditions: optimized_conditions,
                    else_clause: optimized_else,
                })
            }
            _ => Ok(expr),
        }
    }
    
    fn simplify_expression(&self, expr: BQLExpression) -> Result<BQLExpression> {
        match expr {
            BQLExpression::Operator { op, left, right } => {
                match (&**left, &**right) {
                    // Constant folding
                    (BQLExpression::Literal(l), BQLExpression::Literal(r)) => {
                        self.evaluate_constant_expression(&op, l, r)
                    }
                    // Identity operations
                    (_, BQLExpression::Literal(BQLValue::Boolean(true))) if op == BQLOperation::And => {
                        Ok(*left.clone())
                    }
                    (BQLExpression::Literal(BQLValue::Boolean(true)), _) if op == BQLOperation::And => {
                        Ok(*right.clone())
                    }
                    (_, BQLExpression::Literal(BQLValue::Boolean(false))) if op == BQLOperation::Or => {
                        Ok(*left.clone())
                    }
                    (BQLExpression::Literal(BQLValue::Boolean(false)), _) if op == BQLOperation::Or => {
                        Ok(*right.clone())
                    }
                    // Short-circuit evaluations
                    (_, BQLExpression::Literal(BQLValue::Boolean(false))) if op == BQLOperation::And => {
                        Ok(BQLExpression::Literal(BQLValue::Boolean(false)))
                    }
                    (BQLExpression::Literal(BQLValue::Boolean(false)), _) if op == BQLOperation::And => {
                        Ok(BQLExpression::Literal(BQLValue::Boolean(false)))
                    }
                    (_, BQLExpression::Literal(BQLValue::Boolean(true))) if op == BQLOperation::Or => {
                        Ok(BQLExpression::Literal(BQLValue::Boolean(true)))
                    }
                    (BQLExpression::Literal(BQLValue::Boolean(true)), _) if op == BQLOperation::Or => {
                        Ok(BQLExpression::Literal(BQLValue::Boolean(true)))
                    }
                    _ => Ok(BQLExpression::Operator { op, left, right }),
                }
            }
            BQLExpression::UnaryOperator { op, operand } => {
                match &**operand {
                    BQLExpression::Literal(value) => {
                        self.evaluate_unary_constant(&op, value)
                    }
                    _ => Ok(BQLExpression::UnaryOperator { op, operand }),
                }
            }
            _ => Ok(expr),
        }
    }
    
    fn evaluate_constant_expression(&self, op: &BQLOperation, left: &BQLValue, right: &BQLValue) -> Result<BQLExpression> {
        let result = match (op, left, right) {
            (BQLOperation::Add, BQLValue::Integer(a), BQLValue::Integer(b)) => {
                BQLValue::Integer(a + b)
            }
            (BQLOperation::Add, BQLValue::Float(a), BQLValue::Float(b)) => {
                BQLValue::Float(a + b)
            }
            (BQLOperation::Subtract, BQLValue::Integer(a), BQLValue::Integer(b)) => {
                BQLValue::Integer(a - b)
            }
            (BQLOperation::Subtract, BQLValue::Float(a), BQLValue::Float(b)) => {
                BQLValue::Float(a - b)
            }
            (BQLOperation::Multiply, BQLValue::Integer(a), BQLValue::Integer(b)) => {
                BQLValue::Integer(a * b)
            }
            (BQLOperation::Multiply, BQLValue::Float(a), BQLValue::Float(b)) => {
                BQLValue::Float(a * b)
            }
            (BQLOperation::Divide, BQLValue::Integer(a), BQLValue::Integer(b)) if *b != 0 => {
                BQLValue::Float(*a as f64 / *b as f64)
            }
            (BQLOperation::Divide, BQLValue::Float(a), BQLValue::Float(b)) if *b != 0.0 => {
                BQLValue::Float(a / b)
            }
            (BQLOperation::Equal, a, b) => {
                BQLValue::Boolean(a == b)
            }
            (BQLOperation::NotEqual, a, b) => {
                BQLValue::Boolean(a != b)
            }
            (BQLOperation::And, BQLValue::Boolean(a), BQLValue::Boolean(b)) => {
                BQLValue::Boolean(*a && *b)
            }
            (BQLOperation::Or, BQLValue::Boolean(a), BQLValue::Boolean(b)) => {
                BQLValue::Boolean(*a || *b)
            }
            (BQLOperation::LessThan, BQLValue::Integer(a), BQLValue::Integer(b)) => {
                BQLValue::Boolean(a < b)
            }
            (BQLOperation::LessThan, BQLValue::Float(a), BQLValue::Float(b)) => {
                BQLValue::Boolean(a < b)
            }
            (BQLOperation::GreaterThan, BQLValue::Integer(a), BQLValue::Integer(b)) => {
                BQLValue::Boolean(a > b)
            }
            (BQLOperation::GreaterThan, BQLValue::Float(a), BQLValue::Float(b)) => {
                BQLValue::Boolean(a > b)
            }
            _ => return Ok(BQLExpression::Operator {
                op: op.clone(),
                left: Box::new(BQLExpression::Literal(left.clone())),
                right: Box::new(BQLExpression::Literal(right.clone())),
            }),
        };
        
        Ok(BQLExpression::Literal(result))
    }
    
    fn evaluate_unary_constant(&self, op: &UnaryOperation, operand: &BQLValue) -> Result<BQLExpression> {
        let result = match (op, operand) {
            (UnaryOperation::Not, BQLValue::Boolean(b)) => {
                BQLValue::Boolean(!b)
            }
            (UnaryOperation::Negate, BQLValue::Integer(i)) => {
                BQLValue::Integer(-i)
            }
            (UnaryOperation::Negate, BQLValue::Float(f)) => {
                BQLValue::Float(-f)
            }
            (UnaryOperation::Abs, BQLValue::Integer(i)) => {
                BQLValue::Integer(i.abs())
            }
            (UnaryOperation::Abs, BQLValue::Float(f)) => {
                BQLValue::Float(f.abs())
            }
            (UnaryOperation::IsNull, BQLValue::Null) => {
                BQLValue::Boolean(true)
            }
            (UnaryOperation::IsNull, _) => {
                BQLValue::Boolean(false)
            }
            (UnaryOperation::IsNotNull, BQLValue::Null) => {
                BQLValue::Boolean(false)
            }
            (UnaryOperation::IsNotNull, _) => {
                BQLValue::Boolean(true)
            }
            _ => return Ok(BQLExpression::UnaryOperator {
                op: op.clone(),
                operand: Box::new(BQLExpression::Literal(operand.clone())),
            }),
        };
        
        Ok(BQLExpression::Literal(result))
    }
    
    fn optimize_order_by(&self, order_by: Option<Vec<OrderBy>>) -> Result<Option<Vec<OrderBy>>> {
        if let Some(order_clauses) = order_by {
            let mut optimized = Vec::new();
            let mut seen_fields = HashSet::new();
            
            for order_clause in order_clauses {
                if let BQLExpression::Field(field_name) = &order_clause.expression {
                    if !seen_fields.contains(field_name) {
                        seen_fields.insert(field_name.clone());
                        optimized.push(order_clause);
                    }
                } else {
                    optimized.push(order_clause);
                }
            }
            
            Ok(Some(optimized))
        } else {
            Ok(None)
        }
    }
    
    fn optimize_joins(&self, joins: Option<Vec<Join>>) -> Result<Option<Vec<Join>>> {
        if let Some(mut joins) = joins {
            joins.sort_by(|a, b| {
                let a_size = self.statistics.collection_sizes.get(&a.collection).unwrap_or(&1000000);
                let b_size = self.statistics.collection_sizes.get(&b.collection).unwrap_or(&1000000);
                a_size.cmp(b_size)
            });
            
            Ok(Some(joins))
        } else {
            Ok(None)
        }
    }
    
    fn optimize_pipeline_stages(&self, stages: Vec<PipelineStage>) -> Result<Vec<PipelineStage>> {
        let mut optimized = Vec::new();
        let mut i = 0;
        
        while i < stages.len() {
            match &stages[i] {
                PipelineStage::Match { .. } => {
                    optimized.push(stages[i].clone());
                }
                PipelineStage::Sort { .. } => {
                    if let Some(next_stage) = stages.get(i + 1) {
                        if matches!(next_stage, PipelineStage::Limit { .. }) {
                            optimized.push(stages[i + 1].clone());
                            optimized.push(stages[i].clone());
                            i += 1;
                        } else {
                            optimized.push(stages[i].clone());
                        }
                    } else {
                        optimized.push(stages[i].clone());
                    }
                }
                _ => {
                    optimized.push(stages[i].clone());
                }
            }
            i += 1;
        }
        
        let further_optimized = self.merge_adjacent_stages(optimized)?;
        Ok(further_optimized)
    }
    
    fn merge_adjacent_stages(&self, stages: Vec<PipelineStage>) -> Result<Vec<PipelineStage>> {
        let mut result = Vec::new();
        let mut i = 0;
        
        while i < stages.len() {
            match (&stages[i], stages.get(i + 1)) {
                (
                    PipelineStage::Match { condition: cond1 },
                    Some(PipelineStage::Match { condition: cond2 })
                ) => {
                    let merged_condition = BQLExpression::Operator {
                        op: BQLOperation::And,
                        left: Box::new(cond1.clone()),
                        right: Box::new(cond2.clone()),
                    };
                    
                    result.push(PipelineStage::Match {
                        condition: merged_condition,
                    });
                    
                    i += 2;
                }
                _ => {
                    result.push(stages[i].clone());
                    i += 1;
                }
            }
        }
        
        Ok(result)
    }
    
    pub fn update_statistics(&mut self, collection: &str, size: u64) {
        self.statistics.collection_sizes.insert(collection.to_string(), size);
    }
    
    pub fn update_index_statistics(&mut self, index: &str, stats: IndexStatistics) {
        self.statistics.index_statistics.insert(index.to_string(), stats);
    }
}

impl Default for QueryOptimizer {
    fn default() -> Self {
        Self::new()
    }
}