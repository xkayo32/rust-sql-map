mod config;
mod models;
mod db;
mod output;

use anyhow::Result;
use config::Config;
use db::DbMapper;
use output::OutputGenerator;

#[tokio::main]
async fn main() -> Result<()> {
    println!("SQL Server Database Mapper v0.1.0");
    println!("=================================\n");

    // Load configuration
    let config = Config::from_file("config.toml")?;
    println!("✓ Configuração carregada");
    println!("  Servidor: {}:{}", config.database.server, config.database.port);
    println!("  Database: {}\n", config.database.database);

    // Connect and map database
    println!("Conectando ao SQL Server...");
    let mut mapper = DbMapper::new(&config.database).await?;
    println!("✓ Conexão estabelecida\n");

    println!("Mapeando estrutura do banco...");
    let database = mapper.map_database().await?;
    
    // Print summary
    let total_tables: usize = database.schemas.iter()
        .map(|s| s.tables.len())
        .sum();
    
    println!("\n✓ Mapeamento concluído!");
    println!("  Schemas: {}", database.schemas.len());
    println!("  Tabelas: {}\n", total_tables);

    // Generate outputs
    println!("Gerando outputs...");
    OutputGenerator::generate(&database, &config.output.dir, &config.output.formats).await?;

    println!("\n✓ Processo concluído com sucesso!");
    println!("  Arquivos salvos em: {}/", config.output.dir);

    Ok(())
}