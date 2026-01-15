mod auth;
mod config;
mod crypto;
mod error;
mod handlers;
mod middleware;
mod models;
mod repository;

use axum::{
    extract::Request,
    http::Method,
    middleware::from_fn,
    routing::{get, post},
    Router,
};
use sqlx::PgPool;
use std::sync::Arc;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing::{info, Level};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::auth::AuthService;
use crate::config::Config;
use crate::error::AuthError;
use crate::handlers::{health, login, logout, me, refresh_token};
use crate::middleware::auth_middleware::{auth_middleware, AuthState};
use crate::middleware::rate_limit_middleware::{
    create_login_rate_limiter, create_request_rate_limiter,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "auth_sys=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting Auth System...");

    // Load configuration
    let config = Config::from_env()?;
    info!("Configuration loaded");

    // Initialize database connection pool
    let pool = PgPool::connect(&config.database_url()).await?;
    info!("Database connection pool created");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| anyhow::anyhow!("Migration failed: {}", e))?;
    info!("Database migrations completed");

    // Initialize auth service
    let auth_service = Arc::new(AuthService::new(pool.clone(), config.clone()));

    // Create rate limiters
    let login_rate_limiter = create_login_rate_limiter(&config);
    let request_rate_limiter = create_request_rate_limiter(&config);

    // Build application state
    let auth_state = AuthState {
        auth_service: auth_service.clone(),
    };

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers(Any);

    // Build router
    let app = Router::new()
        .route("/health", get(health))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh_token))
        .route(
            "/auth/logout",
            post(logout).layer(from_fn(move |req: Request, next: Next| async move {
                auth_middleware(req, next).await
            })),
        )
        .route(
            "/auth/me",
            get(me).layer(from_fn(move |req: Request, next: Next| async move {
                auth_middleware(req, next).await
            })),
        )
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(cors)
                .into_inner(),
        )
        .with_state(auth_service)
        .layer(axum::middleware::from_fn(move |mut req: Request, next: Next| async move {
            // Add auth state and config to request extensions
            req.extensions_mut().insert(auth_state.clone());
            req.extensions_mut().insert(config.clone());
            next.run(req).await
        }));

    // Start server
    let addr = format!("{}:{}", config.server.host, config.server.port);
    info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

