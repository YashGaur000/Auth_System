use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use crate::error::AuthError;
use crate::models::AccessTokenClaims;
use crate::crypto::CryptoService;
use crate::config::Config;

/// RBAC middleware - checks if user has required permission
pub async fn require_permission(
    req: Request,
    next: Next,
    required_permission: String,
) -> Response {
    // Extract token from Authorization header
    let auth_header = match req.headers().typed_get::<axum_extra::headers::authorization::Bearer>() {
        Some(header) => header,
        None => return AuthError::InvalidToken.into_response(),
    };

    let token = auth_header.token();

    // Get config
    let config = match req.extensions().get::<Config>() {
        Some(c) => c,
        None => return AuthError::Internal("Config not found".to_string()).into_response(),
    };

    // Decode token to get permissions
    let claims = match CryptoService::verify_access_token(token, &config.jwt.access_token_secret) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };

    // Check if user has required permission
    if !claims.permissions.contains(&required_permission) {
        return AuthError::InsufficientPermissions(required_permission).into_response();
    }

    next.run(req).await
}

/// RBAC middleware - checks if user has any of the required permissions
pub async fn require_any_permission(
    req: Request,
    next: Next,
    required_permissions: Vec<String>,
) -> Response {
    let auth_header = match req.headers().typed_get::<axum_extra::headers::authorization::Bearer>() {
        Some(header) => header,
        None => return AuthError::InvalidToken.into_response(),
    };

    let token = auth_header.token();

    let config = match req.extensions().get::<Config>() {
        Some(c) => c,
        None => return AuthError::Internal("Config not found".to_string()).into_response(),
    };

    let claims = match CryptoService::verify_access_token(token, &config.jwt.access_token_secret) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };

    let has_permission = required_permissions
        .iter()
        .any(|p| claims.permissions.contains(p));

    if !has_permission {
        return AuthError::InsufficientPermissions(
            required_permissions.join(" or "),
        ).into_response();
    }

    next.run(req).await
}

/// RBAC middleware - checks if user has required role
pub async fn require_role(
    req: Request,
    next: Next,
    required_role: String,
) -> Response {
    let auth_header = match req.headers().typed_get::<axum_extra::headers::authorization::Bearer>() {
        Some(header) => header,
        None => return AuthError::InvalidToken.into_response(),
    };

    let token = auth_header.token();

    let config = match req.extensions().get::<Config>() {
        Some(c) => c,
        None => return AuthError::Internal("Config not found".to_string()).into_response(),
    };

    let claims = match CryptoService::verify_access_token(token, &config.jwt.access_token_secret) {
        Ok(c) => c,
        Err(e) => return e.into_response(),
    };

    if !claims.roles.contains(&required_role) {
        return AuthError::InsufficientPermissions(format!(
            "Role required: {}",
            required_role
        )).into_response();
    }

    next.run(req).await
}

