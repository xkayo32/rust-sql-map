mod handlers;
mod models;
mod state;
mod error;

use axum::{
    Router,
    routing::{get, post, delete},
};
use tower_http::cors::{CorsLayer, Any};
use std::net::SocketAddr;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::state::AppState;

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sql_mapper_web=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Create app state
    let state = AppState::new();

    // Build router
    let app = Router::new()
        // Health check
        .route("/api/health", get(handlers::health))
        
        // Connection management
        .route("/api/connections", get(handlers::connections::list))
        .route("/api/connections", post(handlers::connections::create))
        .route("/api/connections/:id", delete(handlers::connections::delete))
        .route("/api/connections/:id/test", post(handlers::connections::test))
        
        // Database mapping
        .route("/api/mappings", post(handlers::mappings::create))
        .route("/api/mappings/:id", get(handlers::mappings::get))
        .route("/api/mappings", get(handlers::mappings::list))
        
        // Output generation
        .route("/api/outputs/:mapping_id", post(handlers::outputs::generate))
        
        // Add CORS
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state);

    // Start server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3001));
    tracing::info!("Server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}