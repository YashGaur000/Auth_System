use axum::{
    extract::{Request, State},
    http::StatusCode,
    response::Json,
};
use axum_extra::headers::{authorization::Bearer, Authorization, HeaderMapExt};
use crate::auth::AuthService;
use crate::error::{AuthError, Result};
use crate::middleware::auth_middleware::{AuthState, extract_user};
use crate::models::{
    LoginRequest, LoginResponse, RefreshTokenRequest, RefreshTokenResponse, UserResponse,
};
use serde_json::{json, Value};
use std::sync::Arc;
use validator::Validate;

/// Login handler
pub async fn login(
    State(auth_service): State<Arc<AuthService>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>> {
    req.validate()
        .map_err(|e| AuthError::Validation(e.to_string()))?;

    let response = auth_service.login(req).await?;
    Ok(Json(response))
}

/// Refresh token handler
pub async fn refresh_token(
    State(auth_service): State<Arc<AuthService>>,
    Json(req): Json<RefreshTokenRequest>,
) -> Result<Json<RefreshTokenResponse>> {
    req.validate()
        .map_err(|e| AuthError::Validation(e.to_string()))?;

    let response = auth_service.refresh_token(req).await?;
    Ok(Json(response))
}

/// Logout handler
pub async fn logout(
    State(auth_service): State<Arc<AuthService>>,
    Json(req): Json<RefreshTokenRequest>,
) -> Result<Json<Value>> {
    auth_service.logout(&req.refresh_token).await?;

    Ok(Json(json!({
        "message": "Logged out successfully"
    })))
}

/// Get current user info
pub async fn me(req: Request) -> Result<Json<UserResponse>> {
    let user = extract_user(&req)
        .ok_or_else(|| AuthError::InvalidToken)?;

    // Get roles and permissions (simplified - in production, you'd want to cache this)
    let auth_state = req
        .extensions()
        .get::<AuthState>()
        .ok_or_else(|| AuthError::Internal("Auth state not found".to_string()))?;

    let roles = crate::repository::UserRepository::get_user_roles(
        &auth_state.auth_service.pool,
        user.id,
    )
    .await?;

    let permissions = crate::repository::UserRepository::get_user_permissions(
        &auth_state.auth_service.pool,
        user.id,
    )
    .await?;

    let role_responses: Vec<_> = roles
        .into_iter()
        .map(|r| crate::models::RoleResponse {
            id: r.id,
            name: r.name,
            description: r.description,
            permissions: vec![], // Could be populated if needed
        })
        .collect();

    Ok(Json(UserResponse {
        id: user.id,
        email: user.email.clone(),
        is_active: user.is_active,
        roles: role_responses,
    }))
}

/// Health check endpoint
pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "healthy",
        "service": "auth_sys"
    }))
}

