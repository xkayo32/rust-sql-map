use axum::{
    extract::{State, Path},
    routing::post,
    Json,
    Router,
    response::IntoResponse,
    http::{header, StatusCode},
};
use serde::{Deserialize, Serialize};
use sql_mapper::output::OutputGenerator;
use tempfile::TempDir;
use std::fs;
use std::path::PathBuf;

use crate::{
    error::{ApiError, ApiResult},
    state::AppState,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/generate", post(generate_output))
        .route("/preview/:mapping_id/plantuml", post(preview_plantuml))
}

#[derive(Deserialize)]
struct GenerateOutputRequest {
    mapping_id: String,
    formats: Vec<String>,
}

#[derive(Serialize)]
struct GenerateOutputResponse {
    success: bool,
    message: String,
    files: Vec<FileInfo>,
}

#[derive(Serialize)]
struct FileInfo {
    name: String,
    format: String,
    size_bytes: u64,
}

async fn generate_output(
    State(state): State<AppState>,
    Json(payload): Json<GenerateOutputRequest>,
) -> ApiResult<Json<GenerateOutputResponse>> {
    let mapping = state
        .get_mapping(&payload.mapping_id)
        .ok_or_else(|| ApiError::NotFound("Mapping not found".to_string()))?;
    
    // Create temporary directory for outputs
    let temp_dir = TempDir::new()
        .map_err(|_| ApiError::InternalServerError)?;
    let output_path = temp_dir.path().to_str()
        .ok_or(ApiError::InternalServerError)?;
    
    // Generate outputs
    OutputGenerator::generate(&mapping.database, output_path, &payload.formats)
        .await
        .map_err(|e| ApiError::BadRequest(format!("Failed to generate outputs: {}", e)))?;
    
    // Collect file information
    let mut files = Vec::new();
    for format in &payload.formats {
        let file_name = format!("{}.{}", mapping.database.name, format);
        let file_path = PathBuf::from(output_path).join(&file_name);
        
        if let Ok(metadata) = fs::metadata(&file_path) {
            files.push(FileInfo {
                name: file_name,
                format: format.clone(),
                size_bytes: metadata.len(),
            });
        }
    }
    
    Ok(Json(GenerateOutputResponse {
        success: true,
        message: format!("Generated {} files", files.len()),
        files,
    }))
}

async fn preview_plantuml(
    State(state): State<AppState>,
    Path(mapping_id): Path<String>,
) -> ApiResult<impl IntoResponse> {
    let mapping = state
        .get_mapping(&mapping_id)
        .ok_or_else(|| ApiError::NotFound("Mapping not found".to_string()))?;
    
    // Create temporary directory
    let temp_dir = TempDir::new()
        .map_err(|_| ApiError::InternalServerError)?;
    let output_path = temp_dir.path().to_str()
        .ok_or(ApiError::InternalServerError)?;
    
    // Generate PlantUML
    OutputGenerator::generate(&mapping.database, output_path, &vec!["plantuml".to_string()])
        .await
        .map_err(|e| ApiError::BadRequest(format!("Failed to generate PlantUML: {}", e)))?;
    
    let file_path = PathBuf::from(output_path).join(format!("{}.plantuml", mapping.database.name));
    let content = fs::read_to_string(&file_path)
        .map_err(|_| ApiError::InternalServerError)?;
    
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain")],
        content,
    ))
}