use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Literals
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Null,
    ObjectId(String),
    
    // Identifiers
    Identifier(String),
    
    // Keywords
    Select,
    From,
    Where,
    Insert,
    Into,
    Update,
    Set,
    Delete,
    Create,
    Drop,
    Index,
    Collection,
    Table,
    Join,
    Inner,
    Left,
    Right,
    Full,
    Cross,
    On,
    Order,
    By,
    Group,
    Having,
    Limit,
    Skip,
    Distinct,
    As,
    Asc,
    Desc,
    And,
    Or,
    Not,
    Nor,
    In,
    Like,
    Regex,
    Exists,
    Contains,
    StartsWith,
    EndsWith,
    If,
    Exists as ExistsKeyword,
    Unique,
    Primary,
    Key,
    Foreign,
    References,
    Check,
    Default,
    Null as NullKeyword,
    True,
    False,
    Case,
    When,
    Then,
    Else,
    End,
    Transaction,
    Commit,
    Rollback,
    Begin,
    Pipeline,
    Match,
    Project,
    Unwind,
    Lookup,
    AddFields,
    Replace,
    Out,
    Merge,
    Facet,
    Sample,
    Explain,
    Analyze,
    
    // Operators
    Equal,           // =
    NotEqual,        // != or <>
    LessThan,        // <
    LessEqual,       // <=
    GreaterThan,     // >
    GreaterEqual,    // >=
    Plus,            // +
    Minus,           // -
    Multiply,        // *
    Divide,          // /
    Modulo,          // %
    Power,           // **
    BitwiseAnd,      // &
    BitwiseOr,       // |
    BitwiseXor,      // ^
    BitwiseNot,      // ~
    LeftShift,       // <<
    RightShift,      // >>
    
    // Punctuation
    LeftParen,       // (
    RightParen,      // )
    LeftBracket,     // [
    RightBracket,    // ]
    LeftBrace,       // {
    RightBrace,      // }
    Comma,           // ,
    Semicolon,       // ;
    Dot,             // .
    Colon,           // :
    QuestionMark,    // ?
    AtSign,          // @
    DollarSign,      // $
    
    // Special
    Arrow,           // ->
    DoubleArrow,     // =>
    Range,           // ..
    Wildcard,        // *
    
    // End of file
    EOF,
    
    // Whitespace and comments (usually filtered out)
    Whitespace,
    Comment(String),
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    current_char: Option<char>,
    keywords: HashMap<String, Token>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        let mut lexer = Self {
            input: input.chars().collect(),
            position: 0,
            current_char: None,
            keywords: HashMap::new(),
        };
        
        lexer.init_keywords();
        lexer.current_char = lexer.input.get(0).copied();
        lexer
    }
    
    fn init_keywords(&mut self) {
        let keywords = vec![
            ("SELECT", Token::Select),
            ("FROM", Token::From),
            ("WHERE", Token::Where),
            ("INSERT", Token::Insert),
            ("INTO", Token::Into),
            ("UPDATE", Token::Update),
            ("SET", Token::Set),
            ("DELETE", Token::Delete),
            ("CREATE", Token::Create),
            ("DROP", Token::Drop),
            ("INDEX", Token::Index),
            ("COLLECTION", Token::Collection),
            ("TABLE", Token::Table),
            ("JOIN", Token::Join),
            ("INNER", Token::Inner),
            ("LEFT", Token::Left),
            ("RIGHT", Token::Right),
            ("FULL", Token::Full),
            ("CROSS", Token::Cross),
            ("ON", Token::On),
            ("ORDER", Token::Order),
            ("BY", Token::By),
            ("GROUP", Token::Group),
            ("HAVING", Token::Having),
            ("LIMIT", Token::Limit),
            ("SKIP", Token::Skip),
            ("DISTINCT", Token::Distinct),
            ("AS", Token::As),
            ("ASC", Token::Asc),
            ("DESC", Token::Desc),
            ("AND", Token::And),
            ("OR", Token::Or),
            ("NOT", Token::Not),
            ("NOR", Token::Nor),
            ("IN", Token::In),
            ("LIKE", Token::Like),
            ("REGEX", Token::Regex),
            ("EXISTS", Token::ExistsKeyword),
            ("CONTAINS", Token::Contains),
            ("STARTS_WITH", Token::StartsWith),
            ("ENDS_WITH", Token::EndsWith),
            ("IF", Token::If),
            ("UNIQUE", Token::Unique),
            ("PRIMARY", Token::Primary),
            ("KEY", Token::Key),
            ("FOREIGN", Token::Foreign),
            ("REFERENCES", Token::References),
            ("CHECK", Token::Check),
            ("DEFAULT", Token::Default),
            ("NULL", Token::NullKeyword),
            ("TRUE", Token::True),
            ("FALSE", Token::False),
            ("CASE", Token::Case),
            ("WHEN", Token::When),
            ("THEN", Token::Then),
            ("ELSE", Token::Else),
            ("END", Token::End),
            ("TRANSACTION", Token::Transaction),
            ("COMMIT", Token::Commit),
            ("ROLLBACK", Token::Rollback),
            ("BEGIN", Token::Begin),
            ("PIPELINE", Token::Pipeline),
            ("MATCH", Token::Match),
            ("PROJECT", Token::Project),
            ("UNWIND", Token::Unwind),
            ("LOOKUP", Token::Lookup),
            ("ADD_FIELDS", Token::AddFields),
            ("REPLACE", Token::Replace),
            ("OUT", Token::Out),
            ("MERGE", Token::Merge),
            ("FACET", Token::Facet),
            ("SAMPLE", Token::Sample),
            ("EXPLAIN", Token::Explain),
            ("ANALYZE", Token::Analyze),
        ];
        
        for (keyword, token) in keywords {
            self.keywords.insert(keyword.to_string(), token);
        }
    }
    
    fn advance(&mut self) {
        self.position += 1;
        self.current_char = if self.position >= self.input.len() {
            None
        } else {
            Some(self.input[self.position])
        };
    }
    
    fn peek(&self) -> Option<char> {
        if self.position + 1 >= self.input.len() {
            None
        } else {
            Some(self.input[self.position + 1])
        }
    }
    
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char {
            if ch.is_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }
    
    fn read_string(&mut self, quote_char: char) -> String {
        let mut result = String::new();
        self.advance(); // Skip opening quote
        
        while let Some(ch) = self.current_char {
            if ch == quote_char {
                self.advance(); // Skip closing quote
                break;
            } else if ch == '\\' {
                self.advance();
                if let Some(escaped) = self.current_char {
                    match escaped {
                        'n' => result.push('\n'),
                        't' => result.push('\t'),
                        'r' => result.push('\r'),
                        '\\' => result.push('\\'),
                        '\'' => result.push('\''),
                        '"' => result.push('"'),
                        _ => {
                            result.push('\\');
                            result.push(escaped);
                        }
                    }
                    self.advance();
                }
            } else {
                result.push(ch);
                self.advance();
            }
        }
        
        result
    }
    
    fn read_number(&mut self) -> Token {
        let mut result = String::new();
        let mut has_dot = false;
        
        while let Some(ch) = self.current_char {
            if ch.is_ascii_digit() {
                result.push(ch);
                self.advance();
            } else if ch == '.' && !has_dot {
                has_dot = true;
                result.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        
        if has_dot {
            Token::Float(result.parse().unwrap_or(0.0))
        } else {
            Token::Integer(result.parse().unwrap_or(0))
        }
    }
    
    fn read_identifier(&mut self) -> Token {
        let mut result = String::new();
        
        while let Some(ch) = self.current_char {
            if ch.is_alphanumeric() || ch == '_' {
                result.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        
        let upper_result = result.to_uppercase();
        
        // Check for special boolean and null literals
        match upper_result.as_str() {
            "TRUE" => Token::Boolean(true),
            "FALSE" => Token::Boolean(false),
            "NULL" => Token::Null,
            _ => {
                // Check if it's a keyword
                if let Some(token) = self.keywords.get(&upper_result) {
                    token.clone()
                } else {
                    Token::Identifier(result)
                }
            }
        }
    }
    
    fn read_comment(&mut self) -> Token {
        let mut result = String::new();
        
        // Skip the --
        self.advance();
        self.advance();
        
        while let Some(ch) = self.current_char {
            if ch == '\n' {
                break;
            }
            result.push(ch);
            self.advance();
        }
        
        Token::Comment(result)
    }
    
    pub fn next_token(&mut self) -> Token {
        loop {
            match self.current_char {
                None => return Token::EOF,
                Some(' ') | Some('\t') | Some('\n') | Some('\r') => {
                    self.skip_whitespace();
                    continue;
                }
                Some(ch) if ch.is_ascii_digit() => return self.read_number(),
                Some(ch) if ch.is_alphabetic() || ch == '_' => return self.read_identifier(),
                Some('\'') | Some('"') => {
                    let quote = self.current_char.unwrap();
                    return Token::String(self.read_string(quote));
                }
                Some('-') => {
                    if self.peek() == Some('-') {
                        return self.read_comment();
                    } else if self.peek() == Some('>') {
                        self.advance();
                        self.advance();
                        return Token::Arrow;
                    } else {
                        self.advance();
                        return Token::Minus;
                    }
                }
                Some('=') => {
                    if self.peek() == Some('>') {
                        self.advance();
                        self.advance();
                        return Token::DoubleArrow;
                    } else {
                        self.advance();
                        return Token::Equal;
                    }
                }
                Some('!') => {
                    if self.peek() == Some('=') {
                        self.advance();
                        self.advance();
                        return Token::NotEqual;
                    } else {
                        self.advance();
                        return Token::Not;
                    }
                }
                Some('<') => {
                    match self.peek() {
                        Some('=') => {
                            self.advance();
                            self.advance();
                            return Token::LessEqual;
                        }
                        Some('>') => {
                            self.advance();
                            self.advance();
                            return Token::NotEqual;
                        }
                        Some('<') => {
                            self.advance();
                            self.advance();
                            return Token::LeftShift;
                        }
                        _ => {
                            self.advance();
                            return Token::LessThan;
                        }
                    }
                }
                Some('>') => {
                    match self.peek() {
                        Some('=') => {
                            self.advance();
                            self.advance();
                            return Token::GreaterEqual;
                        }
                        Some('>') => {
                            self.advance();
                            self.advance();
                            return Token::RightShift;
                        }
                        _ => {
                            self.advance();
                            return Token::GreaterThan;
                        }
                    }
                }
                Some('*') => {
                    if self.peek() == Some('*') {
                        self.advance();
                        self.advance();
                        return Token::Power;
                    } else {
                        self.advance();
                        return Token::Multiply;
                    }
                }
                Some('.') => {
                    if self.peek() == Some('.') {
                        self.advance();
                        self.advance();
                        return Token::Range;
                    } else {
                        self.advance();
                        return Token::Dot;
                    }
                }
                Some('+') => { self.advance(); return Token::Plus; }
                Some('/') => { self.advance(); return Token::Divide; }
                Some('%') => { self.advance(); return Token::Modulo; }
                Some('&') => { self.advance(); return Token::BitwiseAnd; }
                Some('|') => { self.advance(); return Token::BitwiseOr; }
                Some('^') => { self.advance(); return Token::BitwiseXor; }
                Some('~') => { self.advance(); return Token::BitwiseNot; }
                Some('(') => { self.advance(); return Token::LeftParen; }
                Some(')') => { self.advance(); return Token::RightParen; }
                Some('[') => { self.advance(); return Token::LeftBracket; }
                Some(']') => { self.advance(); return Token::RightBracket; }
                Some('{') => { self.advance(); return Token::LeftBrace; }
                Some('}') => { self.advance(); return Token::RightBrace; }
                Some(',') => { self.advance(); return Token::Comma; }
                Some(';') => { self.advance(); return Token::Semicolon; }
                Some(':') => { self.advance(); return Token::Colon; }
                Some('?') => { self.advance(); return Token::QuestionMark; }
                Some('@') => { self.advance(); return Token::AtSign; }
                Some('$') => { self.advance(); return Token::DollarSign; }
                Some(_) => {
                    self.advance();
                    continue;
                }
            }
        }
    }
    
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        
        loop {
            let token = self.next_token();
            let is_eof = matches!(token, Token::EOF);
            
            // Skip whitespace and comments in the token stream
            if !matches!(token, Token::Whitespace | Token::Comment(_)) {
                tokens.push(token);
            }
            
            if is_eof {
                break;
            }
        }
        
        tokens
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::Integer(i) => write!(f, "{}", i),
            Token::Float(fl) => write!(f, "{}", fl),
            Token::String(s) => write!(f, "\"{}\"", s),
            Token::Boolean(b) => write!(f, "{}", b),
            Token::Null => write!(f, "NULL"),
            Token::Identifier(id) => write!(f, "{}", id),
            _ => write!(f, "{:?}", self),
        }
    }
}