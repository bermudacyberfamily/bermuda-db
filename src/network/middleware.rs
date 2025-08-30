use axum::{
    extract::Request,
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use std::time::Instant;
use tracing::{info, warn};

pub async fn request_logging(request: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = request.method().clone();
    let uri = request.uri().clone();
    let headers = request.headers().clone();
    
    let response = next.run(request).await;
    
    let duration = start.elapsed();
    let status = response.status();
    
    let user_agent = headers
        .get(header::USER_AGENT)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("unknown");
    
    info!(
        "{} {} {} {:?} - {}",
        method,
        uri,
        status.as_u16(),
        duration,
        user_agent
    );
    
    response
}

pub async fn rate_limiting(request: Request, next: Next) -> Result<Response, StatusCode> {
    // Simple rate limiting implementation
    // In production, this would use a proper rate limiter like Redis or in-memory store
    
    let client_ip = request
        .headers()
        .get("x-forwarded-for")
        .or_else(|| request.headers().get("x-real-ip"))
        .and_then(|h| h.to_str().ok())
        .unwrap_or("unknown");
    
    // For demo purposes, we'll just log and continue
    // Real implementation would check rate limits and reject if exceeded
    if client_ip == "blocked_ip" {
        warn!("Rate limit exceeded for IP: {}", client_ip);
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }
    
    Ok(next.run(request).await)
}

pub async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    
    let headers = response.headers_mut();
    
    headers.insert("X-Content-Type-Options", "nosniff".parse().unwrap());
    headers.insert("X-Frame-Options", "DENY".parse().unwrap());
    headers.insert("X-XSS-Protection", "1; mode=block".parse().unwrap());
    headers.insert(
        "Strict-Transport-Security",
        "max-age=31536000; includeSubDomains".parse().unwrap(),
    );
    headers.insert(
        "Content-Security-Policy",
        "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'"
            .parse()
            .unwrap(),
    );
    
    response
}

pub async fn cors_handler(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    
    // CORS headers are handled by tower-http CorsLayer in server setup
    // This is here for any additional custom CORS logic if needed
    
    response
}

pub async fn error_handler(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    
    // Log errors if status indicates an error
    if response.status().is_client_error() || response.status().is_server_error() {
        warn!(
            "Error response: {} {} -> {}",
            request.method(),
            request.uri(),
            response.status()
        );
    }
    
    response
}