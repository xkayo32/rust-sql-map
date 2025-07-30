use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use chrono::Utc;

use crate::{
    error::AppError,
    models::{Connection, CreateConnectionRequest, TestConnectionResponse},
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
) -> Result<Json<Vec<Connection>>, AppError> {
    let connections = state.connections.read().await;
    let list: Vec<Connection> = connections.values().cloned().collect();
    Ok(Json(list))
}

pub async fn create(
    State(state): State<AppState>,
    Json(req): Json<CreateConnectionRequest>,
) -> Result<Json<Connection>, AppError> {
    let connection = Connection {
        id: Uuid::new_v4(),
        name: req.name,
        server: req.server,
        port: req.port,
        database: req.database,
        username: req.username,
        password: req.password,
        trust_cert: req.trust_cert,
        created_at: Utc::now(),
    };

    let mut connections = state.connections.write().await;
    connections.insert(connection.id, connection.clone());

    Ok(Json(connection))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<(), AppError> {
    let mut connections = state.connections.write().await;
    connections.remove(&id).ok_or(AppError::NotFound)?;
    Ok(())
}

pub async fn test(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<TestConnectionResponse>, AppError> {
    let connections = state.connections.read().await;
    let connection = connections.get(&id).ok_or(AppError::NotFound)?;

    // Create database config
    let db_config = sql_mapper::DatabaseConfig {
        server: connection.server.clone(),
        port: connection.port,
        database: connection.database.clone(),
        username: connection.username.clone(),
        password: connection.password.clone(),
        trust_cert: connection.trust_cert,
    };

    // Try to connect
    match sql_mapper::DbMapper::new(&db_config).await {
        Ok(_) => Ok(Json(TestConnectionResponse {
            success: true,
            message: "Connection successful".to_string(),
        })),
        Err(e) => Ok(Json(TestConnectionResponse {
            success: false,
            message: format!("Connection failed: {}", e),
        })),
    }
}