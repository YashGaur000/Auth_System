use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_extra::headers::{authorization::Bearer, Authorization, HeaderMapExt};
use crate::auth::AuthService;
use crate::error::AuthError;
use crate::models::User;
use std::sync::Arc;

pub struct AuthState {
    pub auth_service: Arc<AuthService>,
}

/// Extract user from request after authentication
pub async fn auth_middleware(
    mut req: Request,
    next: Next,
) -> Response {
    let auth_state = match req.extensions().get::<AuthState>() {
        Some(state) => state,
        None => {
            return AuthError::Internal("Auth state not found".to_string()).into_response();
        }
    };

    // Extract token from Authorization header
    let auth_header = match req.headers().typed_get::<Authorization<Bearer>>() {
        Some(header) => header,
        None => {
            return AuthError::InvalidToken.into_response();
        }
    };

    let token = auth_header.token();

    // Validate token and get user
    let user = match auth_state.auth_service.validate_access_token(token).await {
        Ok(user) => user,
        Err(e) => {
            return e.into_response();
        }
    };

    // Attach user to request extensions
    req.extensions_mut().insert(user);

    next.run(req).await
}

/// Extract authenticated user from request
pub fn extract_user(req: &Request) -> Option<&User> {
    req.extensions().get::<User>()
}

