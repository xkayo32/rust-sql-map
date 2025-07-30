use anyhow::Result;
use sql_mapper::{Config, TuiApp};

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_file("config.toml").unwrap_or_else(|_| {
        // Default configuration if file doesn't exist
        Config::default()
    });

    let mut app = TuiApp::new(config);
    app.run()?;

    Ok(())
}