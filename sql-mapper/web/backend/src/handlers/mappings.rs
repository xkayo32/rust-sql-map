use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use chrono::Utc;

use crate::{
    error::AppError,
    models::{Mapping, CreateMappingRequest},
    state::AppState,
};

pub async fn create(
    State(state): State<AppState>,
    Json(req): Json<CreateMappingRequest>,
) -> Result<Json<Mapping>, AppError> {
    // Get connection
    let connections = state.connections.read().await;
    let connection = connections
        .get(&req.connection_id)
        .ok_or(AppError::BadRequest("Connection not found".to_string()))?;

    // Create database config
    let db_config = sql_mapper::DatabaseConfig {
        server: connection.server.clone(),
        port: connection.port,
        database: connection.database.clone(),
        username: connection.username.clone(),
        password: connection.password.clone(),
        trust_cert: connection.trust_cert,
    };

    // Map database
    let mut mapper = sql_mapper::DbMapper::new(&db_config)
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
    
    let database_data = mapper
        .map_database()
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

    // Create mapping
    let mapping = Mapping {
        id: Uuid::new_v4(),
        connection_id: req.connection_id,
        database_data,
        created_at: Utc::now(),
    };

    // Store mapping
    let mut mappings = state.mappings.write().await;
    mappings.insert(mapping.id, mapping.clone());

    Ok(Json(mapping))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Mapping>, AppError> {
    let mappings = state.mappings.read().await;
    let mapping = mappings
        .get(&id)
        .ok_or(AppError::NotFound)?
        .clone();
    
    Ok(Json(mapping))
}

pub async fn list(
    State(state): State<AppState>,
) -> Result<Json<Vec<Mapping>>, AppError> {
    let mappings = state.mappings.read().await;
    let list: Vec<Mapping> = mappings.values().cloned().collect();
    Ok(Json(list))
}