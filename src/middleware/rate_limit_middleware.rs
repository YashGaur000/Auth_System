use axum::{
    extract::Request,
    middleware::Next,
    response::{IntoResponse, Response},
};
use governor::{Quota, RateLimiter};
use std::num::NonZeroU32;
use std::sync::Arc;

use crate::config::Config;
use crate::error::AuthError;

/// Create rate limiter for login attempts
pub fn create_login_rate_limiter(config: &Config) -> Arc<RateLimiter> {
    let quota = Quota::per_minute(
        NonZeroU32::new(config.rate_limit.login_attempts_per_minute)
            .unwrap_or(NonZeroU32::new(5).unwrap()),
    );
    Arc::new(RateLimiter::direct(quota))
}

/// Create rate limiter for general requests
pub fn create_request_rate_limiter(config: &Config) -> Arc<RateLimiter> {
    let quota = Quota::per_minute(
        NonZeroU32::new(config.rate_limit.requests_per_minute)
            .unwrap_or(NonZeroU32::new(100).unwrap()),
    );
    Arc::new(RateLimiter::direct(quota))
}

/// Rate limit middleware
pub async fn rate_limit_middleware(
    req: Request,
    next: Next,
    rate_limiter: Arc<RateLimiter>,
) -> Response {
    if rate_limiter.check().is_err() {
        return AuthError::RateLimitExceeded.into_response();
    }

    next.run(req).await
}

