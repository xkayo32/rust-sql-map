use axum::{
    extract::{Path, State},
    Json,
};
use uuid::Uuid;
use std::collections::HashMap;

use crate::{
    error::AppError,
    models::GenerateOutputRequest,
    state::AppState,
};

pub async fn generate(
    State(state): State<AppState>,
    Path(mapping_id): Path<Uuid>,
    Json(req): Json<GenerateOutputRequest>,
) -> Result<Json<HashMap<String, String>>, AppError> {
    // Get mapping
    let mappings = state.mappings.read().await;
    let mapping = mappings
        .get(&mapping_id)
        .ok_or(AppError::NotFound)?;

    let mut outputs = HashMap::new();

    for format in &req.formats {
        let content = match format.as_str() {
            "json" => {
                serde_json::to_string_pretty(&mapping.database_data)
                    .map_err(|e| AppError::InternalError(e.into()))?
            }
            "markdown" => {
                generate_markdown(&mapping.database_data)?
            }
            "plantuml" => {
                generate_plantuml(&mapping.database_data)?
            }
            _ => continue,
        };
        
        outputs.insert(format.clone(), content);
    }

    Ok(Json(outputs))
}

fn generate_markdown(database: &sql_mapper::Database) -> Result<String, AppError> {
    let mut md = String::new();
    md.push_str(&format!("# Database: {}\n\n", database.name));

    for schema in &database.schemas {
        md.push_str(&format!("## Schema: {}\n\n", schema.name));

        for table in &schema.tables {
            md.push_str(&format!("### Table: {}.{}\n\n", schema.name, table.name));
            
            // Columns
            md.push_str("#### Columns\n\n");
            md.push_str("| Column | Type | Nullable | Default | Identity |\n");
            md.push_str("|--------|------|----------|---------|----------|\n");
            
            for col in &table.columns {
                let type_str = format_column_type(col);
                md.push_str(&format!(
                    "| {} | {} | {} | {} | {} |\n",
                    col.name,
                    type_str,
                    if col.is_nullable { "Yes" } else { "No" },
                    col.default_value.as_deref().unwrap_or("-"),
                    if col.is_identity { "Yes" } else { "No" },
                ));
            }
            md.push_str("\n");
        }
    }

    Ok(md)
}

fn generate_plantuml(database: &sql_mapper::Database) -> Result<String, AppError> {
    let mut puml = String::new();
    puml.push_str("@startuml\n");
    puml.push_str("!define primary_key(x) <b><color:#b8861b><&key></color> x</b>\n");
    puml.push_str("!define foreign_key(x) <color:#aaaaaa><&key></color> x\n");
    puml.push_str("!define column(x) <color:#efefef><&media-record></color> x\n");
    puml.push_str("!define table(x) entity x << (T, #ffebcd) >>\n\n");
    puml.push_str("hide empty methods\n");
    puml.push_str("hide empty fields\n");
    puml.push_str("skinparam linetype ortho\n\n");

    for schema in &database.schemas {
        puml.push_str(&format!("package \"{}\" {{\n", schema.name));
        
        for table in &schema.tables {
            puml.push_str(&format!("  table(\"{}\") {{\n", table.name));
            
            let pk_columns: Vec<String> = table.primary_keys.iter()
                .flat_map(|pk| &pk.columns)
                .cloned()
                .collect();

            let fk_columns: Vec<String> = table.foreign_keys.iter()
                .map(|fk| fk.column.clone())
                .collect();

            for col in &table.columns {
                let type_str = format_column_type(col);
                let nullable = if col.is_nullable { "NULL" } else { "NOT NULL" };
                
                if pk_columns.contains(&col.name) {
                    puml.push_str(&format!("    primary_key({}) : {} {}\n", 
                        col.name, type_str, nullable));
                } else if fk_columns.contains(&col.name) {
                    puml.push_str(&format!("    foreign_key({}) : {} {}\n", 
                        col.name, type_str, nullable));
                } else {
                    puml.push_str(&format!("    column({}) : {} {}\n", 
                        col.name, type_str, nullable));
                }
            }
            
            puml.push_str("  }\n\n");
        }
        
        puml.push_str("}\n\n");
    }

    // Relationships
    for schema in &database.schemas {
        for table in &schema.tables {
            for fk in &table.foreign_keys {
                let from = format!("{}.{}", schema.name, table.name);
                let to = format!("{}.{}", fk.referenced_schema, fk.referenced_table);
                puml.push_str(&format!("\"{}\" }}o--|| \"{}\" : \"{}\"\n", 
                    from, to, fk.name));
            }
        }
    }

    puml.push_str("\n@enduml");
    Ok(puml)
}

fn format_column_type(col: &sql_mapper::Column) -> String {
    match col.data_type.as_str() {
        "varchar" | "char" | "nvarchar" | "nchar" => {
            if let Some(len) = col.max_length {
                format!("{}({})", col.data_type, len)
            } else {
                col.data_type.clone()
            }
        }
        "decimal" | "numeric" => {
            if let (Some(p), Some(s)) = (col.precision, col.scale) {
                format!("{}({},{})", col.data_type, p, s)
            } else {
                col.data_type.clone()
            }
        }
        _ => col.data_type.clone()
    }
}