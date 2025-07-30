mod connections;
mod mappings;
mod outputs;

use axum::{Router, routing::get};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .nest("/connections", connections::routes())
        .nest("/mappings", mappings::routes())
        .nest("/outputs", outputs::routes())
}

async fn health() -> &'static str {
    "OK"
}