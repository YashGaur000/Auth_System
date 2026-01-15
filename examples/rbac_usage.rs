// Example: How to use RBAC middleware in your routes
// This is a reference implementation showing how to protect routes with permissions

use axum::{
    extract::Request,
    middleware::from_fn,
    routing::get,
    Router,
};
use crate::middleware::rbac_middleware::{require_permission, require_role};

// Example route protected by permission
pub fn create_protected_router() -> Router {
    Router::new()
        // Protect route with specific permission
        .route(
            "/orders",
            get(create_order_handler)
                .layer(from_fn(move |req: Request, next| async move {
                    require_permission(req, next, "order:create".to_string()).await
                })),
        )
        // Protect route with role requirement
        .route(
            "/admin/users",
            get(list_users_handler)
                .layer(from_fn(move |req: Request, next| async move {
                    require_role(req, next, "ADMIN".to_string()).await
                })),
        )
        // Protect route with any of multiple permissions
        .route(
            "/orders/:id",
            get(get_order_handler)
                .layer(from_fn(move |req: Request, next| async move {
                    require_any_permission(
                        req,
                        next,
                        vec!["order:read".to_string(), "order:update".to_string()],
                    )
                    .await
                })),
        )
}

async fn create_order_handler() -> &'static str {
    "Order created"
}

async fn list_users_handler() -> &'static str {
    "Users list"
}

async fn get_order_handler() -> &'static str {
    "Order details"
}

