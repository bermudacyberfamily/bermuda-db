use axum::{
    extract::{Request, TypedHeader},
    headers::{authorization::Bearer, Authorization},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use tracing::{error, warn};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // Subject (user ID)
    pub username: String,
    pub roles: Vec<String>,
    pub exp: usize,   // Expiration time
    pub iat: usize,   // Issued at
    pub iss: String,  // Issuer
}

#[derive(Debug, Clone)]
pub struct AuthConfig {
    pub secret: String,
    pub token_duration_hours: u64,
    pub issuer: String,
    pub require_auth: bool,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            secret: "bermuda-db-secret-key-change-in-production".to_string(),
            token_duration_hours: 24,
            issuer: "bermuda-db".to_string(),
            require_auth: false, // Disabled by default for development
        }
    }
}

pub struct AuthService {
    config: AuthConfig,
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl AuthService {
    pub fn new(config: AuthConfig) -> Self {
        let encoding_key = EncodingKey::from_secret(config.secret.as_bytes());
        let decoding_key = DecodingKey::from_secret(config.secret.as_bytes());
        
        Self {
            config,
            encoding_key,
            decoding_key,
        }
    }
    
    pub fn generate_token(&self, user_id: &str, username: &str, roles: Vec<String>) -> Result<String, jsonwebtoken::errors::Error> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs() as usize;
        
        let exp = now + (self.config.token_duration_hours * 3600) as usize;
        
        let claims = Claims {
            sub: user_id.to_string(),
            username: username.to_string(),
            roles,
            exp,
            iat: now,
            iss: self.config.issuer.clone(),
        };
        
        encode(&Header::default(), &claims, &self.encoding_key)
    }
    
    pub fn verify_token(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[self.config.issuer.clone()]);
        
        let token_data = decode::<Claims>(token, &self.decoding_key, &validation)?;
        Ok(token_data.claims)
    }
    
    pub fn has_permission(&self, claims: &Claims, required_role: &str) -> bool {
        claims.roles.contains(&required_role.to_string()) || 
        claims.roles.contains(&"admin".to_string())
    }
}

// Middleware for JWT authentication
pub async fn jwt_auth_middleware(
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // For demo purposes, we'll create a simple auth service
    let auth_service = AuthService::new(AuthConfig::default());
    
    match auth_service.verify_token(auth.token()) {
        Ok(claims) => {
            // Add claims to request extensions for use in handlers
            request.extensions_mut().insert(claims);
            Ok(next.run(request).await)
        }
        Err(e) => {
            warn!("JWT verification failed: {}", e);
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

// Optional authentication middleware (skips if no auth header)
pub async fn optional_jwt_auth_middleware(
    auth_header: Option<TypedHeader<Authorization<Bearer>>>,
    mut request: Request,
    next: Next,
) -> Response {
    if let Some(TypedHeader(auth)) = auth_header {
        let auth_service = AuthService::new(AuthConfig::default());
        
        if let Ok(claims) = auth_service.verify_token(auth.token()) {
            request.extensions_mut().insert(claims);
        }
    }
    
    next.run(request).await
}

// Role-based authorization middleware
pub fn require_role(required_role: &'static str) -> impl Fn(Request, Next) -> Result<Response, StatusCode> + Clone {
    move |request: Request, next: Next| async move {
        if let Some(claims) = request.extensions().get::<Claims>() {
            let auth_service = AuthService::new(AuthConfig::default());
            
            if auth_service.has_permission(claims, required_role) {
                Ok(next.run(request).await)
            } else {
                warn!("User {} lacks required role: {}", claims.username, required_role);
                Err(StatusCode::FORBIDDEN)
            }
        } else {
            error!("No authentication claims found in request");
            Err(StatusCode::UNAUTHORIZED)
        }
    }
}

// Admin-only middleware
pub async fn admin_only_middleware(
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if let Some(claims) = request.extensions().get::<Claims>() {
        let auth_service = AuthService::new(AuthConfig::default());
        
        if auth_service.has_permission(claims, "admin") {
            Ok(next.run(request).await)
        } else {
            warn!("User {} attempted admin operation without permission", claims.username);
            Err(StatusCode::FORBIDDEN)
        }
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub expires_in: u64,
    pub user: UserInfo,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub roles: Vec<String>,
}

// Simple in-memory user store for demo purposes
// In production, this would be backed by a database
pub struct UserStore {
    users: std::collections::HashMap<String, User>,
}

#[derive(Debug, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password_hash: String,
    pub roles: Vec<String>,
    pub active: bool,
}

impl UserStore {
    pub fn new() -> Self {
        let mut users = std::collections::HashMap::new();
        
        // Add default admin user
        users.insert("admin".to_string(), User {
            id: "1".to_string(),
            username: "admin".to_string(),
            password_hash: "admin_hash".to_string(), // In production, use proper password hashing
            roles: vec!["admin".to_string(), "read".to_string(), "write".to_string()],
            active: true,
        });
        
        // Add default read-only user
        users.insert("readonly".to_string(), User {
            id: "2".to_string(),
            username: "readonly".to_string(),
            password_hash: "readonly_hash".to_string(),
            roles: vec!["read".to_string()],
            active: true,
        });
        
        Self { users }
    }
    
    pub fn authenticate(&self, username: &str, password: &str) -> Option<&User> {
        if let Some(user) = self.users.get(username) {
            // In production, use proper password verification
            if user.active && user.password_hash == format!("{}_hash", password) {
                Some(user)
            } else {
                None
            }
        } else {
            None
        }
    }
    
    pub fn get_user(&self, username: &str) -> Option<&User> {
        self.users.get(username)
    }
}

impl Default for UserStore {
    fn default() -> Self {
        Self::new()
    }
}