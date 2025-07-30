use axum::{
    extract::{State, Path},
    routing::{get, post},
    Json,
    Router,
};
use serde::{Deserialize, Serialize};
use sql_mapper::db::DbMapper;
use sql_mapper::config::DatabaseConfig;

use crate::{
    error::{ApiError, ApiResult},
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(create_mapping))
        .route("/:id", get(get_mapping))
        .route("/:id/tables", get(get_tables))
        .route("/:id/search", post(search_tables))
}

#[derive(Deserialize)]
struct CreateMappingRequest {
    connection_id: String,
}

#[derive(Serialize)]
struct MappingResponse {
    id: String,
    connection_id: String,
    database_name: String,
    schemas_count: usize,
    tables_count: usize,
    created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Deserialize)]
struct SearchRequest {
    query: String,
    search_type: SearchType,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum SearchType {
    TableName,
    ColumnName,
    All,
}

#[derive(Serialize)]
struct TableInfo {
    schema: String,
    name: String,
    columns_count: usize,
    has_primary_key: bool,
    foreign_keys_count: usize,
}

async fn create_mapping(
    State(state): State<AppState>,
    Json(payload): Json<CreateMappingRequest>,
) -> ApiResult<Json<MappingResponse>> {
    let connection = state
        .get_connection(&payload.connection_id)
        .ok_or_else(|| ApiError::NotFound("Connection not found".to_string()))?;
    
    let db_config = DatabaseConfig {
        server: connection.config.server,
        port: connection.config.port,
        database: connection.config.database,
        username: connection.config.username,
        password: connection.config.password,
        trust_cert: connection.config.trust_cert,
    };
    
    let mut mapper = DbMapper::new(&db_config)
        .await
        .map_err(|e| ApiError::DatabaseConnection(e.to_string()))?;
    
    let database = mapper
        .map_database()
        .await
        .map_err(|e| ApiError::DatabaseConnection(e.to_string()))?;
    
    let tables_count: usize = database.schemas.iter()
        .map(|s| s.tables.len())
        .sum();
    
    let mapping = state.save_mapping(payload.connection_id, database);
    
    Ok(Json(MappingResponse {
        id: mapping.id,
        connection_id: mapping.connection_id,
        database_name: mapping.database.name,
        schemas_count: mapping.database.schemas.len(),
        tables_count,
        created_at: mapping.created_at,
    }))
}

async fn get_mapping(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<sql_mapper::models::Database>> {
    let mapping = state
        .get_mapping(&id)
        .ok_or_else(|| ApiError::NotFound("Mapping not found".to_string()))?;
    
    Ok(Json(mapping.database))
}

async fn get_tables(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<Vec<TableInfo>>> {
    let mapping = state
        .get_mapping(&id)
        .ok_or_else(|| ApiError::NotFound("Mapping not found".to_string()))?;
    
    let tables: Vec<TableInfo> = mapping.database.schemas
        .iter()
        .flat_map(|schema| {
            schema.tables.iter().map(|table| TableInfo {
                schema: schema.name.clone(),
                name: table.name.clone(),
                columns_count: table.columns.len(),
                has_primary_key: !table.primary_keys.is_empty(),
                foreign_keys_count: table.foreign_keys.len(),
            })
        })
        .collect();
    
    Ok(Json(tables))
}

async fn search_tables(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<SearchRequest>,
) -> ApiResult<Json<Vec<TableInfo>>> {
    let mapping = state
        .get_mapping(&id)
        .ok_or_else(|| ApiError::NotFound("Mapping not found".to_string()))?;
    
    let query = payload.query.to_lowercase();
    let tables: Vec<TableInfo> = mapping.database.schemas
        .iter()
        .flat_map(|schema| {
            schema.tables.iter().filter_map(|table| {
                let matches = match payload.search_type {
                    SearchType::TableName => {
                        table.name.to_lowercase().contains(&query)
                    }
                    SearchType::ColumnName => {
                        table.columns.iter().any(|col| col.name.to_lowercase().contains(&query))
                    }
                    SearchType::All => {
                        table.name.to_lowercase().contains(&query) ||
                        table.columns.iter().any(|col| col.name.to_lowercase().contains(&query))
                    }
                };
                
                if matches {
                    Some(TableInfo {
                        schema: schema.name.clone(),
                        name: table.name.clone(),
                        columns_count: table.columns.len(),
                        has_primary_key: !table.primary_keys.is_empty(),
                        foreign_keys_count: table.foreign_keys.len(),
                    })
                } else {
                    None
                }
            })
        })
        .collect();
    
    Ok(Json(tables))
}