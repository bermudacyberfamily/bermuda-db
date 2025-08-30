use super::lexer::{Lexer, Token};
use super::ast::*;
use anyhow::{Result, anyhow};

pub struct BQLParser {
    tokens: Vec<Token>,
    position: usize,
    current_token: Token,
}

impl BQLParser {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            position: 0,
            current_token: Token::EOF,
        }
    }
    
    pub fn parse(&self, input: &str) -> Result<BQLStatement> {
        let mut lexer = Lexer::new(input);
        let tokens = lexer.tokenize();
        
        let mut parser = Self {
            tokens,
            position: 0,
            current_token: Token::EOF,
        };
        
        if !parser.tokens.is_empty() {
            parser.current_token = parser.tokens[0].clone();
        }
        
        parser.parse_statement()
    }
    
    fn advance(&mut self) -> Result<()> {
        self.position += 1;
        if self.position < self.tokens.len() {
            self.current_token = self.tokens[self.position].clone();
        } else {
            self.current_token = Token::EOF;
        }
        Ok(())
    }
    
    fn expect_token(&mut self, expected: Token) -> Result<()> {
        if std::mem::discriminant(&self.current_token) == std::mem::discriminant(&expected) {
            self.advance()?;
            Ok(())
        } else {
            Err(anyhow!("Expected {:?}, found {:?}", expected, self.current_token))
        }
    }
    
    fn parse_statement(&mut self) -> Result<BQLStatement> {
        match &self.current_token {
            Token::Select => self.parse_select(),
            Token::Insert => self.parse_insert(),
            Token::Update => self.parse_update(),
            Token::Delete => self.parse_delete(),
            Token::Create => self.parse_create(),
            Token::Drop => self.parse_drop(),
            Token::Explain => self.parse_explain(),
            Token::Transaction => self.parse_transaction(),
            Token::Pipeline => self.parse_pipeline(),
            _ => Err(anyhow!("Unexpected token: {:?}", self.current_token)),
        }
    }
    
    fn parse_select(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Select)?;
        
        let fields = self.parse_select_fields()?;
        
        self.expect_token(Token::From)?;
        let from = self.parse_identifier()?;
        
        let mut where_clause = None;
        let mut order_by = None;
        let mut group_by = None;
        let mut having = None;
        let mut limit = None;
        let mut skip = None;
        let mut join = None;
        
        while !matches!(self.current_token, Token::EOF | Token::Semicolon) {
            match &self.current_token {
                Token::Where => {
                    self.advance()?;
                    where_clause = Some(self.parse_expression()?);
                }
                Token::Join | Token::Inner | Token::Left | Token::Right | Token::Full | Token::Cross => {
                    if join.is_none() {
                        join = Some(Vec::new());
                    }
                    join.as_mut().unwrap().push(self.parse_join()?);
                }
                Token::Order => {
                    self.advance()?;
                    self.expect_token(Token::By)?;
                    order_by = Some(self.parse_order_by()?);
                }
                Token::Group => {
                    self.advance()?;
                    self.expect_token(Token::By)?;
                    group_by = Some(self.parse_group_by()?);
                }
                Token::Having => {
                    self.advance()?;
                    having = Some(self.parse_expression()?);
                }
                Token::Limit => {
                    self.advance()?;
                    limit = Some(self.parse_integer()?);
                }
                Token::Skip => {
                    self.advance()?;
                    skip = Some(self.parse_integer()?);
                }
                _ => break,
            }
        }
        
        Ok(BQLStatement::Select {
            fields,
            from,
            where_clause,
            order_by,
            group_by,
            having,
            limit,
            skip,
            join,
        })
    }
    
    fn parse_insert(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Insert)?;
        self.expect_token(Token::Into)?;
        
        let into = self.parse_identifier()?;
        
        let mut values = Vec::new();
        let mut on_conflict = None;
        
        if matches!(self.current_token, Token::LeftParen) {
            self.advance()?;
            
            while !matches!(self.current_token, Token::RightParen) {
                values.push(self.parse_expression()?);
                if matches!(self.current_token, Token::Comma) {
                    self.advance()?;
                }
            }
            
            self.expect_token(Token::RightParen)?;
        } else {
            values.push(self.parse_expression()?);
        }
        
        Ok(BQLStatement::Insert {
            into,
            values,
            on_conflict,
        })
    }
    
    fn parse_update(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Update)?;
        
        let table = self.parse_identifier()?;
        
        self.expect_token(Token::Set)?;
        
        let mut set = Vec::new();
        loop {
            let field = self.parse_identifier()?;
            self.expect_token(Token::Equal)?;
            let value = self.parse_expression()?;
            
            set.push(Assignment { field, value });
            
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            } else {
                break;
            }
        }
        
        let mut where_clause = None;
        let mut limit = None;
        
        if matches!(self.current_token, Token::Where) {
            self.advance()?;
            where_clause = Some(self.parse_expression()?);
        }
        
        if matches!(self.current_token, Token::Limit) {
            self.advance()?;
            limit = Some(self.parse_integer()?);
        }
        
        Ok(BQLStatement::Update {
            table,
            set,
            where_clause,
            limit,
        })
    }
    
    fn parse_delete(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Delete)?;
        self.expect_token(Token::From)?;
        
        let from = self.parse_identifier()?;
        
        let mut where_clause = None;
        let mut limit = None;
        
        if matches!(self.current_token, Token::Where) {
            self.advance()?;
            where_clause = Some(self.parse_expression()?);
        }
        
        if matches!(self.current_token, Token::Limit) {
            self.advance()?;
            limit = Some(self.parse_integer()?);
        }
        
        Ok(BQLStatement::Delete {
            from,
            where_clause,
            limit,
        })
    }
    
    fn parse_create(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Create)?;
        
        match &self.current_token {
            Token::Collection | Token::Table => {
                self.advance()?;
                let name = self.parse_identifier()?;
                let options = CollectionOptions::default();
                
                Ok(BQLStatement::CreateCollection { name, options })
            }
            Token::Index => {
                self.advance()?;
                let name = self.parse_identifier()?;
                
                self.expect_token(Token::On)?;
                let collection = self.parse_identifier()?;
                
                self.expect_token(Token::LeftParen)?;
                let mut fields = Vec::new();
                
                while !matches!(self.current_token, Token::RightParen) {
                    let field = self.parse_identifier()?;
                    let direction = if matches!(self.current_token, Token::Asc) {
                        self.advance()?;
                        Some(OrderDirection::Ascending)
                    } else if matches!(self.current_token, Token::Desc) {
                        self.advance()?;
                        Some(OrderDirection::Descending)
                    } else {
                        None
                    };
                    
                    fields.push(IndexField {
                        field,
                        direction,
                        weight: None,
                    });
                    
                    if matches!(self.current_token, Token::Comma) {
                        self.advance()?;
                    }
                }
                
                self.expect_token(Token::RightParen)?;
                
                Ok(BQLStatement::CreateIndex {
                    name,
                    collection,
                    fields,
                    index_type: IndexType::BTree,
                    unique: false,
                })
            }
            _ => Err(anyhow!("Expected COLLECTION or INDEX after CREATE")),
        }
    }
    
    fn parse_drop(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Drop)?;
        
        match &self.current_token {
            Token::Collection | Token::Table => {
                self.advance()?;
                let name = self.parse_identifier()?;
                
                Ok(BQLStatement::DropCollection {
                    name,
                    if_exists: false,
                })
            }
            Token::Index => {
                self.advance()?;
                let name = self.parse_identifier()?;
                
                Ok(BQLStatement::DropIndex {
                    name,
                    if_exists: false,
                })
            }
            _ => Err(anyhow!("Expected COLLECTION or INDEX after DROP")),
        }
    }
    
    fn parse_explain(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Explain)?;
        
        let analyze = if matches!(self.current_token, Token::Analyze) {
            self.advance()?;
            true
        } else {
            false
        };
        
        let statement = Box::new(self.parse_statement()?);
        
        Ok(BQLStatement::Explain { statement, analyze })
    }
    
    fn parse_transaction(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Transaction)?;
        
        let mut statements = Vec::new();
        
        while !matches!(self.current_token, Token::EOF | Token::Commit | Token::Rollback) {
            statements.push(self.parse_statement()?);
            if matches!(self.current_token, Token::Semicolon) {
                self.advance()?;
            }
        }
        
        Ok(BQLStatement::Transaction {
            statements,
            isolation: IsolationLevel::ReadCommitted,
        })
    }
    
    fn parse_pipeline(&mut self) -> Result<BQLStatement> {
        self.expect_token(Token::Pipeline)?;
        self.expect_token(Token::From)?;
        
        let collection = self.parse_identifier()?;
        
        self.expect_token(Token::LeftBracket)?;
        let mut stages = Vec::new();
        
        while !matches!(self.current_token, Token::RightBracket) {
            stages.push(self.parse_pipeline_stage()?);
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            }
        }
        
        self.expect_token(Token::RightBracket)?;
        
        Ok(BQLStatement::Pipeline { collection, stages })
    }
    
    fn parse_pipeline_stage(&mut self) -> Result<PipelineStage> {
        match &self.current_token {
            Token::Match => {
                self.advance()?;
                self.expect_token(Token::Colon)?;
                let condition = self.parse_expression()?;
                Ok(PipelineStage::Match { condition })
            }
            Token::Project => {
                self.advance()?;
                self.expect_token(Token::Colon)?;
                let fields = self.parse_project_fields()?;
                Ok(PipelineStage::Project { fields })
            }
            Token::Limit => {
                self.advance()?;
                self.expect_token(Token::Colon)?;
                let count = self.parse_integer()?;
                Ok(PipelineStage::Limit { count })
            }
            Token::Skip => {
                self.advance()?;
                self.expect_token(Token::Colon)?;
                let count = self.parse_integer()?;
                Ok(PipelineStage::Skip { count })
            }
            _ => Err(anyhow!("Unknown pipeline stage: {:?}", self.current_token)),
        }
    }
    
    fn parse_expression(&mut self) -> Result<BQLExpression> {
        self.parse_or_expression()
    }
    
    fn parse_or_expression(&mut self) -> Result<BQLExpression> {
        let mut left = self.parse_and_expression()?;
        
        while matches!(self.current_token, Token::Or) {
            self.advance()?;
            let right = self.parse_and_expression()?;
            left = BQLExpression::Operator {
                op: BQLOperation::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_and_expression(&mut self) -> Result<BQLExpression> {
        let mut left = self.parse_equality_expression()?;
        
        while matches!(self.current_token, Token::And) {
            self.advance()?;
            let right = self.parse_equality_expression()?;
            left = BQLExpression::Operator {
                op: BQLOperation::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_equality_expression(&mut self) -> Result<BQLExpression> {
        let mut left = self.parse_comparison_expression()?;
        
        while matches!(self.current_token, Token::Equal | Token::NotEqual) {
            let op = match self.current_token {
                Token::Equal => BQLOperation::Equal,
                Token::NotEqual => BQLOperation::NotEqual,
                _ => unreachable!(),
            };
            self.advance()?;
            let right = self.parse_comparison_expression()?;
            left = BQLExpression::Operator {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_comparison_expression(&mut self) -> Result<BQLExpression> {
        let mut left = self.parse_additive_expression()?;
        
        while matches!(self.current_token, 
            Token::LessThan | Token::LessEqual | 
            Token::GreaterThan | Token::GreaterEqual |
            Token::In | Token::Like | Token::Contains) {
            
            let op = match self.current_token {
                Token::LessThan => BQLOperation::LessThan,
                Token::LessEqual => BQLOperation::LessThanOrEqual,
                Token::GreaterThan => BQLOperation::GreaterThan,
                Token::GreaterEqual => BQLOperation::GreaterThanOrEqual,
                Token::In => BQLOperation::In,
                Token::Like => BQLOperation::Matches,
                Token::Contains => BQLOperation::Contains,
                _ => unreachable!(),
            };
            self.advance()?;
            let right = self.parse_additive_expression()?;
            left = BQLExpression::Operator {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_additive_expression(&mut self) -> Result<BQLExpression> {
        let mut left = self.parse_multiplicative_expression()?;
        
        while matches!(self.current_token, Token::Plus | Token::Minus) {
            let op = match self.current_token {
                Token::Plus => BQLOperation::Add,
                Token::Minus => BQLOperation::Subtract,
                _ => unreachable!(),
            };
            self.advance()?;
            let right = self.parse_multiplicative_expression()?;
            left = BQLExpression::Operator {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_multiplicative_expression(&mut self) -> Result<BQLExpression> {
        let mut left = self.parse_unary_expression()?;
        
        while matches!(self.current_token, Token::Multiply | Token::Divide | Token::Modulo) {
            let op = match self.current_token {
                Token::Multiply => BQLOperation::Multiply,
                Token::Divide => BQLOperation::Divide,
                Token::Modulo => BQLOperation::Modulo,
                _ => unreachable!(),
            };
            self.advance()?;
            let right = self.parse_unary_expression()?;
            left = BQLExpression::Operator {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        
        Ok(left)
    }
    
    fn parse_unary_expression(&mut self) -> Result<BQLExpression> {
        match &self.current_token {
            Token::Not => {
                self.advance()?;
                let operand = self.parse_unary_expression()?;
                Ok(BQLExpression::UnaryOperator {
                    op: UnaryOperation::Not,
                    operand: Box::new(operand),
                })
            }
            Token::Minus => {
                self.advance()?;
                let operand = self.parse_unary_expression()?;
                Ok(BQLExpression::UnaryOperator {
                    op: UnaryOperation::Negate,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_primary_expression(),
        }
    }
    
    fn parse_primary_expression(&mut self) -> Result<BQLExpression> {
        match &self.current_token {
            Token::Integer(i) => {
                let value = *i;
                self.advance()?;
                Ok(BQLExpression::Literal(BQLValue::Integer(value)))
            }
            Token::Float(f) => {
                let value = *f;
                self.advance()?;
                Ok(BQLExpression::Literal(BQLValue::Float(value)))
            }
            Token::String(s) => {
                let value = s.clone();
                self.advance()?;
                Ok(BQLExpression::Literal(BQLValue::String(value)))
            }
            Token::Boolean(b) => {
                let value = *b;
                self.advance()?;
                Ok(BQLExpression::Literal(BQLValue::Boolean(value)))
            }
            Token::Null => {
                self.advance()?;
                Ok(BQLExpression::Literal(BQLValue::Null))
            }
            Token::Identifier(id) => {
                let field = id.clone();
                self.advance()?;
                
                if matches!(self.current_token, Token::LeftParen) {
                    let args = self.parse_function_args()?;
                    Ok(BQLExpression::Function { name: field, args })
                } else if matches!(self.current_token, Token::Dot) {
                    let mut path = vec![field];
                    while matches!(self.current_token, Token::Dot) {
                        self.advance()?;
                        path.push(self.parse_identifier()?);
                    }
                    Ok(BQLExpression::NestedField(path))
                } else {
                    Ok(BQLExpression::Field(field))
                }
            }
            Token::LeftParen => {
                self.advance()?;
                let expr = self.parse_expression()?;
                self.expect_token(Token::RightParen)?;
                Ok(expr)
            }
            Token::LeftBracket => {
                self.parse_array_literal()
            }
            Token::LeftBrace => {
                self.parse_object_literal()
            }
            _ => Err(anyhow!("Unexpected token in expression: {:?}", self.current_token)),
        }
    }
    
    fn parse_function_args(&mut self) -> Result<Vec<BQLExpression>> {
        self.expect_token(Token::LeftParen)?;
        let mut args = Vec::new();
        
        while !matches!(self.current_token, Token::RightParen) {
            args.push(self.parse_expression()?);
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            }
        }
        
        self.expect_token(Token::RightParen)?;
        Ok(args)
    }
    
    fn parse_array_literal(&mut self) -> Result<BQLExpression> {
        self.expect_token(Token::LeftBracket)?;
        let mut elements = Vec::new();
        
        while !matches!(self.current_token, Token::RightBracket) {
            elements.push(self.parse_expression()?);
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            }
        }
        
        self.expect_token(Token::RightBracket)?;
        Ok(BQLExpression::Array(elements))
    }
    
    fn parse_object_literal(&mut self) -> Result<BQLExpression> {
        self.expect_token(Token::LeftBrace)?;
        let mut fields = Vec::new();
        
        while !matches!(self.current_token, Token::RightBrace) {
            let key = self.parse_identifier()?;
            self.expect_token(Token::Colon)?;
            let value = self.parse_expression()?;
            
            fields.push((key, value));
            
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            }
        }
        
        self.expect_token(Token::RightBrace)?;
        Ok(BQLExpression::Object(fields))
    }
    
    fn parse_select_fields(&mut self) -> Result<Vec<BQLExpression>> {
        let mut fields = Vec::new();
        
        if matches!(self.current_token, Token::Wildcard | Token::Multiply) {
            self.advance()?;
            fields.push(BQLExpression::Wildcard);
        } else {
            loop {
                fields.push(self.parse_expression()?);
                
                if matches!(self.current_token, Token::Comma) {
                    self.advance()?;
                } else {
                    break;
                }
            }
        }
        
        Ok(fields)
    }
    
    fn parse_order_by(&mut self) -> Result<Vec<OrderBy>> {
        let mut order_by = Vec::new();
        
        loop {
            let expression = self.parse_expression()?;
            let direction = if matches!(self.current_token, Token::Asc) {
                self.advance()?;
                OrderDirection::Ascending
            } else if matches!(self.current_token, Token::Desc) {
                self.advance()?;
                OrderDirection::Descending
            } else {
                OrderDirection::Ascending
            };
            
            order_by.push(OrderBy { expression, direction });
            
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            } else {
                break;
            }
        }
        
        Ok(order_by)
    }
    
    fn parse_group_by(&mut self) -> Result<Vec<BQLExpression>> {
        let mut group_by = Vec::new();
        
        loop {
            group_by.push(self.parse_expression()?);
            
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            } else {
                break;
            }
        }
        
        Ok(group_by)
    }
    
    fn parse_join(&mut self) -> Result<Join> {
        let join_type = match &self.current_token {
            Token::Inner => {
                self.advance()?;
                self.expect_token(Token::Join)?;
                JoinType::Inner
            }
            Token::Left => {
                self.advance()?;
                self.expect_token(Token::Join)?;
                JoinType::Left
            }
            Token::Right => {
                self.advance()?;
                self.expect_token(Token::Join)?;
                JoinType::Right
            }
            Token::Full => {
                self.advance()?;
                self.expect_token(Token::Join)?;
                JoinType::Full
            }
            Token::Cross => {
                self.advance()?;
                self.expect_token(Token::Join)?;
                JoinType::Cross
            }
            Token::Join => {
                self.advance()?;
                JoinType::Inner
            }
            _ => return Err(anyhow!("Expected JOIN keyword")),
        };
        
        let collection = self.parse_identifier()?;
        
        self.expect_token(Token::On)?;
        let on_condition = self.parse_expression()?;
        
        Ok(Join {
            join_type,
            collection,
            on_condition,
        })
    }
    
    fn parse_project_fields(&mut self) -> Result<Vec<(String, BQLExpression)>> {
        self.expect_token(Token::LeftBrace)?;
        let mut fields = Vec::new();
        
        while !matches!(self.current_token, Token::RightBrace) {
            let key = self.parse_identifier()?;
            self.expect_token(Token::Colon)?;
            let expr = self.parse_expression()?;
            
            fields.push((key, expr));
            
            if matches!(self.current_token, Token::Comma) {
                self.advance()?;
            }
        }
        
        self.expect_token(Token::RightBrace)?;
        Ok(fields)
    }
    
    fn parse_identifier(&mut self) -> Result<String> {
        if let Token::Identifier(id) = &self.current_token {
            let result = id.clone();
            self.advance()?;
            Ok(result)
        } else {
            Err(anyhow!("Expected identifier, found {:?}", self.current_token))
        }
    }
    
    fn parse_integer(&mut self) -> Result<u64> {
        if let Token::Integer(i) = &self.current_token {
            if *i >= 0 {
                let result = *i as u64;
                self.advance()?;
                Ok(result)
            } else {
                Err(anyhow!("Expected positive integer, found {}", i))
            }
        } else {
            Err(anyhow!("Expected integer, found {:?}", self.current_token))
        }
    }
}