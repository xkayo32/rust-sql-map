use anyhow::Result;
use std::fs;
use std::path::Path;
use comfy_table::Table as ComfyTable;

use crate::models::*;

pub struct OutputGenerator;

impl OutputGenerator {
    pub async fn generate(database: &Database, output_dir: &str, formats: &[String]) -> Result<()> {
        fs::create_dir_all(output_dir)?;

        for format in formats {
            match format.as_str() {
                "json" => Self::generate_json(database, output_dir)?,
                "markdown" => Self::generate_markdown(database, output_dir)?,
                "plantuml" => Self::generate_plantuml(database, output_dir)?,
                _ => eprintln!("Formato desconhecido: {}", format),
            }
        }

        Ok(())
    }

    fn generate_json(database: &Database, output_dir: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(database)?;
        let path = Path::new(output_dir).join("database_schema.json");
        fs::write(path, json)?;
        println!("✓ JSON gerado: database_schema.json");
        Ok(())
    }

    fn generate_markdown(database: &Database, output_dir: &str) -> Result<()> {
        let mut md = String::new();
        md.push_str(&format!("# Database: {}\n\n", database.name));

        for schema in &database.schemas {
            md.push_str(&format!("## Schema: {}\n\n", schema.name));

            for table in &schema.tables {
                md.push_str(&format!("### Table: {}.{}\n\n", schema.name, table.name));

                // Columns
                md.push_str("#### Columns\n\n");
                let mut col_table = ComfyTable::new();
                col_table.set_header(vec!["Column", "Type", "Nullable", "Default", "Identity"]);

                for col in &table.columns {
                    let type_str = format_column_type(col);
                    let nullable = if col.is_nullable { "Yes" } else { "No" };
                    let default = col.default_value.as_deref().unwrap_or("-");
                    let identity = if col.is_identity { "Yes" } else { "No" };
                    col_table.add_row(vec![
                        &col.name,
                        &type_str,
                        nullable,
                        default,
                        identity,
                    ]);
                }
                md.push_str(&col_table.to_string());
                md.push_str("\n\n");

                // Primary Keys
                if !table.primary_keys.is_empty() {
                    md.push_str("#### Primary Keys\n\n");
                    for pk in &table.primary_keys {
                        md.push_str(&format!("- **{}**: {}\n", pk.name, pk.columns.join(", ")));
                    }
                    md.push_str("\n");
                }

                // Foreign Keys
                if !table.foreign_keys.is_empty() {
                    md.push_str("#### Foreign Keys\n\n");
                    let mut fk_table = ComfyTable::new();
                    fk_table.set_header(vec!["Name", "Column", "References", "On Delete", "On Update"]);

                    for fk in &table.foreign_keys {
                        let ref_str = format!("{}.{}.{}", 
                            fk.referenced_schema, fk.referenced_table, fk.referenced_column);
                        fk_table.add_row(vec![
                            &fk.name,
                            &fk.column,
                            &ref_str,
                            &fk.delete_action,
                            &fk.update_action,
                        ]);
                    }
                    md.push_str(&fk_table.to_string());
                    md.push_str("\n\n");
                }

                // Indexes
                if !table.indexes.is_empty() {
                    md.push_str("#### Indexes\n\n");
                    for idx in &table.indexes {
                        let mut attrs = Vec::new();
                        if idx.is_primary { attrs.push("PRIMARY"); }
                        if idx.is_unique { attrs.push("UNIQUE"); }
                        if idx.is_clustered { attrs.push("CLUSTERED"); }
                        
                        md.push_str(&format!("- **{}** [{}]: {}\n", 
                            idx.name, 
                            attrs.join(", "),
                            idx.columns.join(", ")
                        ));
                    }
                    md.push_str("\n");
                }
            }
        }

        let path = Path::new(output_dir).join("database_documentation.md");
        fs::write(path, md)?;
        println!("✓ Markdown gerado: database_documentation.md");
        Ok(())
    }

    fn generate_plantuml(database: &Database, output_dir: &str) -> Result<()> {
        let mut puml = String::new();
        puml.push_str("@startuml\n");
        puml.push_str("!define primary_key(x) <b><color:#b8861b><&key></color> x</b>\n");
        puml.push_str("!define foreign_key(x) <color:#aaaaaa><&key></color> x\n");
        puml.push_str("!define column(x) <color:#efefef><&media-record></color> x\n");
        puml.push_str("!define table(x) entity x << (T, #ffebcd) >>\n\n");
        puml.push_str("hide empty methods\n");
        puml.push_str("hide empty fields\n");
        puml.push_str("skinparam linetype ortho\n\n");

        // Render tables
        for schema in &database.schemas {
            puml.push_str(&format!("package \"{}\" {{\n", schema.name));
            
            for table in &schema.tables {
                puml.push_str(&format!("  table(\"{}\") {{\n", table.name));
                
                // Primary key columns
                let pk_columns: Vec<String> = table.primary_keys.iter()
                    .flat_map(|pk| &pk.columns)
                    .cloned()
                    .collect();

                // Foreign key columns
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

        // Render relationships
        for schema in &database.schemas {
            for table in &schema.tables {
                for fk in &table.foreign_keys {
                    let from = if schema.name == "dbo" {
                        table.name.clone()
                    } else {
                        format!("{}.{}", schema.name, table.name)
                    };
                    
                    let to = if fk.referenced_schema == "dbo" {
                        fk.referenced_table.clone()
                    } else {
                        format!("{}.{}", fk.referenced_schema, fk.referenced_table)
                    };
                    
                    puml.push_str(&format!("\"{}\" }}o--|| \"{}\" : \"{}\"\n", 
                        from, to, fk.name));
                }
            }
        }

        puml.push_str("\n@enduml");

        let path = Path::new(output_dir).join("database_diagram.puml");
        fs::write(path, puml)?;
        println!("✓ PlantUML gerado: database_diagram.puml");
        Ok(())
    }
}

fn format_column_type(col: &Column) -> String {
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