#[derive(Debug, Clone, PartialEq)]
pub enum BQLStatement {
    Select {
        fields: Vec<BQLExpression>,
        from: String,
        where_clause: Option<BQLExpression>,
        order_by: Option<Vec<OrderBy>>,
        group_by: Option<Vec<BQLExpression>>,
        having: Option<BQLExpression>,
        limit: Option<u64>,
        skip: Option<u64>,
        join: Option<Vec<Join>>,
    },
    Insert {
        into: String,
        values: Vec<BQLExpression>,
        on_conflict: Option<ConflictResolution>,
    },
    Update {
        table: String,
        set: Vec<Assignment>,
        where_clause: Option<BQLExpression>,
        limit: Option<u64>,
    },
    Delete {
        from: String,
        where_clause: Option<BQLExpression>,
        limit: Option<u64>,
    },
    CreateCollection {
        name: String,
        options: CollectionOptions,
    },
    CreateIndex {
        name: String,
        collection: String,
        fields: Vec<IndexField>,
        index_type: IndexType,
        unique: bool,
    },
    DropCollection {
        name: String,
        if_exists: bool,
    },
    DropIndex {
        name: String,
        if_exists: bool,
    },
    Explain {
        statement: Box<BQLStatement>,
        analyze: bool,
    },
    Transaction {
        statements: Vec<BQLStatement>,
        isolation: IsolationLevel,
    },
    Pipeline {
        collection: String,
        stages: Vec<PipelineStage>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum BQLExpression {
    Literal(BQLValue),
    Field(String),
    NestedField(Vec<String>),
    Function {
        name: String,
        args: Vec<BQLExpression>,
    },
    Operator {
        op: BQLOperation,
        left: Box<BQLExpression>,
        right: Box<BQLExpression>,
    },
    UnaryOperator {
        op: UnaryOperation,
        operand: Box<BQLExpression>,
    },
    Array(Vec<BQLExpression>),
    Object(Vec<(String, BQLExpression)>),
    Subquery(Box<BQLStatement>),
    Case {
        conditions: Vec<(BQLExpression, BQLExpression)>,
        else_clause: Option<Box<BQLExpression>>,
    },
    Regex {
        pattern: String,
        flags: Option<String>,
    },
    Wildcard,
    All,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BQLValue {
    Null,
    Boolean(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Array(Vec<BQLValue>),
    Object(Vec<(String, BQLValue)>),
    Binary(Vec<u8>),
    Date(chrono::DateTime<chrono::Utc>),
    ObjectId(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum BQLOperation {
    Equal,
    NotEqual,
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    In,
    NotIn,
    Contains,
    StartsWith,
    EndsWith,
    Matches,
    NotMatches,
    And,
    Or,
    Nor,
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    LeftShift,
    RightShift,
    Concat,
    ArrayContains,
    ArrayContainsAll,
    ArraySize,
    Exists,
    Type,
    Near,
    GeoIntersects,
    GeoWithin,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOperation {
    Not,
    Negate,
    BitwiseNot,
    Abs,
    Ceil,
    Floor,
    Round,
    Sqrt,
    ToUpper,
    ToLower,
    Trim,
    Length,
    IsNull,
    IsNotNull,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OrderBy {
    pub expression: BQLExpression,
    pub direction: OrderDirection,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OrderDirection {
    Ascending,
    Descending,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assignment {
    pub field: String,
    pub value: BQLExpression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Join {
    pub join_type: JoinType,
    pub collection: String,
    pub on_condition: BQLExpression,
}

#[derive(Debug, Clone, PartialEq)]
pub enum JoinType {
    Inner,
    Left,
    Right,
    Full,
    Cross,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConflictResolution {
    Ignore,
    Replace,
    Update(Vec<Assignment>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CollectionOptions {
    pub capped: Option<bool>,
    pub max_size: Option<u64>,
    pub max_documents: Option<u64>,
    pub validator: Option<BQLExpression>,
    pub validation_level: Option<ValidationLevel>,
    pub validation_action: Option<ValidationAction>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValidationLevel {
    Off,
    Strict,
    Moderate,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValidationAction {
    Error,
    Warn,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexField {
    pub field: String,
    pub direction: Option<OrderDirection>,
    pub weight: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IndexType {
    BTree,
    Hash,
    Text,
    Geo2d,
    Geo2dSphere,
    Compound,
    Sparse,
    Partial,
}

#[derive(Debug, Clone, PartialEq)]
pub enum IsolationLevel {
    ReadUncommitted,
    ReadCommitted,
    RepeatableRead,
    Serializable,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PipelineStage {
    Match { condition: BQLExpression },
    Project { fields: Vec<(String, BQLExpression)> },
    Group {
        id: BQLExpression,
        aggregations: Vec<(String, AggregationOp)>,
    },
    Sort { order: Vec<OrderBy> },
    Limit { count: u64 },
    Skip { count: u64 },
    Unwind { field: String, preserve_null: bool },
    Lookup {
        from: String,
        local_field: String,
        foreign_field: String,
        as_field: String,
    },
    AddFields { fields: Vec<(String, BQLExpression)> },
    Replace { replacement: BQLExpression },
    Out { collection: String },
    Merge {
        into: String,
        on: Vec<String>,
        when_matched: MergeAction,
        when_not_matched: MergeAction,
    },
    Facet { facets: Vec<(String, Vec<PipelineStage>)> },
    Sample { size: u64 },
    IndexStats,
    CollStats,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AggregationOp {
    Count,
    Sum(BQLExpression),
    Avg(BQLExpression),
    Min(BQLExpression),
    Max(BQLExpression),
    First(BQLExpression),
    Last(BQLExpression),
    Push(BQLExpression),
    AddToSet(BQLExpression),
    StdDev(BQLExpression),
    StdDevPop(BQLExpression),
    Percentile { expr: BQLExpression, percentile: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub enum MergeAction {
    Replace,
    KeepExisting,
    Merge,
    Pipeline(Vec<PipelineStage>),
    Fail,
    Discard,
}

impl Default for CollectionOptions {
    fn default() -> Self {
        Self {
            capped: None,
            max_size: None,
            max_documents: None,
            validator: None,
            validation_level: None,
            validation_action: None,
        }
    }
}