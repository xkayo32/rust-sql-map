use axum::{
    extract::{State, Path},
    routing::{get, post, delete},
    Json,
    Router,
};
use serde::{Deserialize, Serialize};
use sql_mapper::db::DbMapper;
use sql_mapper::config::DatabaseConfig;

use crate::{
    error::{ApiError, ApiResult},
    state::{AppState, ConnectionConfig},
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_connections).post(create_connection))
        .route("/:id", get(get_connection).delete(delete_connection))
        .route("/:id/test", post(test_connection))
}

#[derive(Serialize)]
struct ConnectionResponse {
    id: String,
    name: String,
    server: String,
    port: u16,
    database: String,
    username: String,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
struct CreateConnectionRequest {
    name: String,
    server: String,
    port: u16,
    database: String,
    username: String,
    password: String,
    trust_cert: bool,
}

#[derive(Serialize)]
struct TestConnectionResponse {
    success: bool,
    message: String,
    server_version: Option<String>,
}

async fn list_connections(
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<ConnectionResponse>>> {
    let connections = state.list_connections();
    let response: Vec<ConnectionResponse> = connections
        .into_iter()
        .map(|conn| ConnectionResponse {
            id: conn.id,
            name: conn.name,
            server: conn.config.server,
            port: conn.config.port,
            database: conn.config.database,
            username: conn.config.username,
            created_at: conn.created_at,
            updated_at: conn.updated_at,
        })
        .collect();
    
    Ok(Json(response))
}

async fn create_connection(
    State(state): State<AppState>,
    Json(payload): Json<CreateConnectionRequest>,
) -> ApiResult<Json<ConnectionResponse>> {
    let config = ConnectionConfig {
        server: payload.server,
        port: payload.port,
        database: payload.database,
        username: payload.username,
        password: payload.password,
        trust_cert: payload.trust_cert,
    };
    
    let connection = state.save_connection(payload.name, config);
    
    Ok(Json(ConnectionResponse {
        id: connection.id,
        name: connection.name,
        server: connection.config.server,
        port: connection.config.port,
        database: connection.config.database,
        username: connection.config.username,
        created_at: connection.created_at,
        updated_at: connection.updated_at,
    }))
}

async fn get_connection(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<ConnectionResponse>> {
    let connection = state
        .get_connection(&id)
        .ok_or_else(|| ApiError::NotFound("Connection not found".to_string()))?;
    
    Ok(Json(ConnectionResponse {
        id: connection.id,
        name: connection.name,
        server: connection.config.server,
        port: connection.config.port,
        database: connection.config.database,
        username: connection.config.username,
        created_at: connection.created_at,
        updated_at: connection.updated_at,
    }))
}

async fn delete_connection(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    let mut connections = state.connections.lock().unwrap();
    connections.remove(&id)
        .ok_or_else(|| ApiError::NotFound("Connection not found".to_string()))?;
    
    Ok(Json(serde_json::json!({ "message": "Connection deleted successfully" })))
}

async fn test_connection(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<TestConnectionResponse>> {
    let connection = state
        .get_connection(&id)
        .ok_or_else(|| ApiError::NotFound("Connection not found".to_string()))?;
    
    let db_config = DatabaseConfig {
        server: connection.config.server,
        port: connection.config.port,
        database: connection.config.database,
        username: connection.config.username,
        password: connection.config.password,
        trust_cert: connection.config.trust_cert,
    };
    
    match DbMapper::new(&db_config).await {
        Ok(_mapper) => {
            Ok(Json(TestConnectionResponse {
                success: true,
                message: "Connection successful".to_string(),
                server_version: Some("SQL Server".to_string()),
            }))
        }
        Err(e) => {
            Ok(Json(TestConnectionResponse {
                success: false,
                message: format!("Connection failed: {}", e),
                server_version: None,
            }))
        }
    }
}