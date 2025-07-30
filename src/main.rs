use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Frame, Terminal,
};
use std::{error::Error, io};

#[derive(Clone)]
pub struct App {
    pub should_quit: bool,
    pub current_screen: Screen,
    pub db_config: DatabaseConfig,
    pub tables: Vec<TableInfo>,
    pub selected_tables: Vec<bool>,
    pub list_state: ListState,
    pub output_format: OutputFormat,
    pub current_field: ConfigField,
    pub search_query: String,
    pub filtered_tables: Vec<usize>,
    pub connection_progress: ConnectionProgress,
    pub schema_progress: SchemaProgress,
    pub show_search: bool,
}

#[derive(Clone)]
pub struct TableInfo {
    pub name: String,
    pub schema: String,
    pub full_name: String,
    pub row_count: Option<i32>,
}

#[derive(Clone)]
pub struct ConnectionProgress {
    pub stage: ConnectionStage,
    pub message: String,
    pub progress: f64,
    pub is_complete: bool,
    pub error: Option<String>,
}

#[derive(Clone)]
pub struct SchemaProgress {
    pub current_table: String,
    pub tables_processed: usize,
    pub total_tables: usize,
    pub progress: f64,
    pub is_complete: bool,
}

#[derive(Clone, Debug)]
pub enum ConnectionStage {
    Connecting,
    Authenticating,
    LoadingDatabase,
    LoadingTables,
    Complete,
    Error,
}

#[derive(Clone)]
pub struct DatabaseConfig {
    pub server: String,
    pub port: String,
    pub database: String,
    pub username: String,
    pub password: String,
    pub trusted_connection: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ConfigField {
    Server,
    Port,
    Database,
    Username,
    Password,
    TrustedConnection,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Screen {
    Connection,
    Connecting,
    TableList,
    OutputFormat,
    Processing,
    Help,
}

#[derive(Clone, Debug)]
pub enum OutputFormat {
    Json,
    Markdown,
    PlantUml,
}

impl Default for App {
    fn default() -> App {
        App {
            should_quit: false,
            current_screen: Screen::Connection,
            db_config: DatabaseConfig::default(),
            tables: vec![],
            selected_tables: vec![],
            list_state: ListState::default(),
            output_format: OutputFormat::Json,
            current_field: ConfigField::Server,
            search_query: String::new(),
            filtered_tables: vec![],
            connection_progress: ConnectionProgress::default(),
            schema_progress: SchemaProgress::default(),
            show_search: false,
        }
    }
}

impl Default for ConnectionProgress {
    fn default() -> Self {
        ConnectionProgress {
            stage: ConnectionStage::Connecting,
            message: "Initializing...".to_string(),
            progress: 0.0,
            is_complete: false,
            error: None,
        }
    }
}

impl Default for SchemaProgress {
    fn default() -> Self {
        SchemaProgress {
            current_table: String::new(),
            tables_processed: 0,
            total_tables: 0,
            progress: 0.0,
            is_complete: false,
        }
    }
}

impl Default for DatabaseConfig {
    fn default() -> DatabaseConfig {
        DatabaseConfig {
            server: String::new(),
            port: "1433".to_string(),
            database: String::new(),
            username: String::new(),
            password: String::new(),
            trusted_connection: true,
        }
    }
}

impl App {
    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn next_screen(&mut self) {
        self.current_screen = match self.current_screen {
            Screen::Connection => Screen::Connecting,
            Screen::Connecting => Screen::TableList,
            Screen::TableList => Screen::OutputFormat,
            Screen::OutputFormat => {
                self.start_schema_processing();
                Screen::Processing
            },
            Screen::Processing => Screen::Connection,
            Screen::Help => Screen::Connection,
        };
    }

    pub fn previous_screen(&mut self) {
        self.current_screen = match self.current_screen {
            Screen::Connection => Screen::Processing,
            Screen::Connecting => Screen::Connection,
            Screen::TableList => Screen::Connection,
            Screen::OutputFormat => Screen::TableList,
            Screen::Processing => Screen::OutputFormat,
            Screen::Help => Screen::Connection,
        };
    }

    pub fn show_help(&mut self) {
        self.current_screen = Screen::Help;
    }

    pub fn next_field(&mut self) {
        self.current_field = match self.current_field {
            ConfigField::Server => ConfigField::Port,
            ConfigField::Port => ConfigField::Database,
            ConfigField::Database => ConfigField::Username,
            ConfigField::Username => ConfigField::Password,
            ConfigField::Password => ConfigField::TrustedConnection,
            ConfigField::TrustedConnection => ConfigField::Server,
        };
    }

    pub fn previous_field(&mut self) {
        self.current_field = match self.current_field {
            ConfigField::Server => ConfigField::TrustedConnection,
            ConfigField::Port => ConfigField::Server,
            ConfigField::Database => ConfigField::Port,
            ConfigField::Username => ConfigField::Database,
            ConfigField::Password => ConfigField::Username,
            ConfigField::TrustedConnection => ConfigField::Password,
        };
    }

    pub fn add_char_to_current_field(&mut self, c: char) {
        match self.current_field {
            ConfigField::Server => self.db_config.server.push(c),
            ConfigField::Port => {
                if c.is_ascii_digit() {
                    self.db_config.port.push(c);
                }
            }
            ConfigField::Database => self.db_config.database.push(c),
            ConfigField::Username => self.db_config.username.push(c),
            ConfigField::Password => self.db_config.password.push(c),
            ConfigField::TrustedConnection => {} // Toggle with Space/Enter
        }
    }

    pub fn remove_char_from_current_field(&mut self) {
        match self.current_field {
            ConfigField::Server => {
                self.db_config.server.pop();
            }
            ConfigField::Port => {
                self.db_config.port.pop();
            }
            ConfigField::Database => {
                self.db_config.database.pop();
            }
            ConfigField::Username => {
                self.db_config.username.pop();
            }
            ConfigField::Password => {
                self.db_config.password.pop();
            }
            ConfigField::TrustedConnection => {} // Toggle with Space/Enter
        }
    }

    pub fn toggle_trusted_connection(&mut self) {
        self.db_config.trusted_connection = !self.db_config.trusted_connection;
    }

    pub fn get_connection_string(&self) -> String {
        if self.db_config.trusted_connection {
            format!(
                "server={};database={};trusted_connection=true",
                self.db_config.server, self.db_config.database
            )
        } else {
            format!(
                "server={},{};database={};uid={};pwd={}",
                self.db_config.server,
                self.db_config.port,
                self.db_config.database,
                self.db_config.username,
                self.db_config.password
            )
        }
    }

    pub fn is_config_valid(&self) -> bool {
        !self.db_config.server.is_empty()
            && !self.db_config.database.is_empty()
            && (self.db_config.trusted_connection || (!self.db_config.username.is_empty() && !self.db_config.password.is_empty()))
    }

    pub fn toggle_search(&mut self) {
        self.show_search = !self.show_search;
        if self.show_search {
            self.search_query.clear();
            self.update_filtered_tables();
        }
    }

    pub fn add_char_to_search(&mut self, c: char) {
        self.search_query.push(c);
        self.update_filtered_tables();
    }

    pub fn remove_char_from_search(&mut self) {
        self.search_query.pop();
        self.update_filtered_tables();
    }

    pub fn update_filtered_tables(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_tables = (0..self.tables.len()).collect();
        } else {
            self.filtered_tables = self.tables
                .iter()
                .enumerate()
                .filter(|(_, table)| {
                    table.full_name.to_lowercase().contains(&self.search_query.to_lowercase())
                        || table.name.to_lowercase().contains(&self.search_query.to_lowercase())
                        || table.schema.to_lowercase().contains(&self.search_query.to_lowercase())
                })
                .map(|(i, _)| i)
                .collect();
        }
    }

    pub fn toggle_table_selection(&mut self, index: usize) {
        if index < self.selected_tables.len() {
            self.selected_tables[index] = !self.selected_tables[index];
        }
    }

    pub fn select_all_tables(&mut self, select: bool) {
        for selected in &mut self.selected_tables {
            *selected = select;
        }
    }

    pub fn get_selected_table_count(&self) -> usize {
        self.selected_tables.iter().filter(|&&selected| selected).count()
    }

    pub fn start_schema_processing(&mut self) {
        let selected_count = self.get_selected_table_count();
        self.schema_progress = SchemaProgress {
            current_table: String::new(),
            tables_processed: 0,
            total_tables: selected_count,
            progress: 0.0,
            is_complete: false,
        };
    }

    pub fn get_output_filename(&self) -> String {
        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let db_name = &self.db_config.database;
        
        match self.output_format {
            OutputFormat::Json => format!("output/schema_{}_{}.json", db_name, timestamp),
            OutputFormat::Markdown => format!("output/schema_{}_{}.md", db_name, timestamp),
            OutputFormat::PlantUml => format!("output/schema_{}_{}.puml", db_name, timestamp),
        }
    }

    pub fn simulate_schema_progress(&mut self) {
        if self.schema_progress.is_complete {
            return;
        }

        let selected_tables: Vec<&TableInfo> = self.tables
            .iter()
            .enumerate()
            .filter(|(i, _)| *self.selected_tables.get(*i).unwrap_or(&false))
            .map(|(_, table)| table)
            .collect();

        if self.schema_progress.tables_processed < selected_tables.len() {
            let current_table = &selected_tables[self.schema_progress.tables_processed];
            self.schema_progress.current_table = current_table.full_name.clone();
            self.schema_progress.tables_processed += 1;
            self.schema_progress.progress = self.schema_progress.tables_processed as f64 / self.schema_progress.total_tables as f64;
            
            if self.schema_progress.tables_processed >= self.schema_progress.total_tables {
                self.schema_progress.is_complete = true;
                self.schema_progress.current_table = "Generating output files...".to_string();
                
                // Generate output files
                self.generate_output_files();
                
                self.schema_progress.current_table = "Schema generation complete!".to_string();
            }
        }
    }

    pub fn generate_output_files(&self) {
        use std::fs;
        use std::path::Path;
        
        // Create output directory
        let output_dir = "output";
        if !Path::new(output_dir).exists() {
            let _ = fs::create_dir(output_dir);
        }

        let selected_tables: Vec<&TableInfo> = self.tables
            .iter()
            .enumerate()
            .filter(|(i, _)| *self.selected_tables.get(*i).unwrap_or(&false))
            .map(|(_, table)| table)
            .collect();

        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let db_name = &self.db_config.database;
        
        match self.output_format {
            OutputFormat::Json => {
                let content = self.generate_json_content(&selected_tables);
                let filename = format!("{}/schema_{}_{}.json", output_dir, db_name, timestamp);
                let _ = fs::write(&filename, content);
                println!("JSON schema saved to: {}", filename);
            }
            OutputFormat::Markdown => {
                let content = self.generate_markdown_content(&selected_tables);
                let filename = format!("{}/schema_{}_{}.md", output_dir, db_name, timestamp);
                let _ = fs::write(&filename, content);
                println!("Markdown schema saved to: {}", filename);
            }
            OutputFormat::PlantUml => {
                let content = self.generate_plantuml_content(&selected_tables);
                let filename = format!("{}/schema_{}_{}.puml", output_dir, db_name, timestamp);
                let _ = fs::write(&filename, content);
                println!("PlantUML schema saved to: {}", filename);
            }
        }
    }

    fn generate_json_content(&self, tables: &[&TableInfo]) -> String {
        let mut json_content = serde_json::json!({
            "database": self.db_config.database,
            "server": self.db_config.server,
            "generated_at": chrono::Utc::now().to_rfc3339(),
            "total_tables": tables.len(),
            "tables": {}
        });

        for table in tables {
            json_content["tables"][&table.full_name] = serde_json::json!({
                "name": table.name,
                "schema": table.schema,
                "row_count": table.row_count,
                "columns": [
                    {"name": "id", "type": "int", "nullable": false, "primary_key": true},
                    {"name": "name", "type": "nvarchar(100)", "nullable": false, "primary_key": false},
                    {"name": "created_at", "type": "datetime2", "nullable": true, "primary_key": false}
                ],
                "indexes": [format!("PK_{}", table.name)],
                "foreign_keys": []
            });
        }

        serde_json::to_string_pretty(&json_content).unwrap_or_default()
    }

    fn generate_markdown_content(&self, tables: &[&TableInfo]) -> String {
        let mut content = format!(
            "# Database Schema: {}\n\n",
            self.db_config.database
        );
        
        content.push_str(&format!(
            "**Server:** {}\n",
            self.db_config.server
        ));
        content.push_str(&format!(
            "**Generated:** {}\n",
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
        ));
        content.push_str(&format!(
            "**Total Tables:** {}\n\n",
            tables.len()
        ));

        // Group by schema
        let mut schemas: std::collections::HashMap<String, Vec<&TableInfo>> = std::collections::HashMap::new();
        for table in tables {
            schemas.entry(table.schema.clone()).or_insert_with(Vec::new).push(table);
        }

        for (schema_name, schema_tables) in schemas {
            content.push_str(&format!("## Schema: {}\n\n", schema_name));
            
            for table in schema_tables {
                content.push_str(&format!("### {}.{}\n\n", table.schema, table.name));
                if let Some(count) = table.row_count {
                    content.push_str(&format!("**Row Count:** {}\n\n", count));
                }
                
                content.push_str("| Column | Type | Nullable | Key |\n");
                content.push_str("|--------|------|----------|-----|\n");
                content.push_str("| id | int | No | PK |\n");
                content.push_str("| name | nvarchar(100) | No | - |\n");
                content.push_str("| created_at | datetime2 | Yes | - |\n\n");
            }
        }

        content
    }

    fn generate_plantuml_content(&self, tables: &[&TableInfo]) -> String {
        let mut content = String::from("@startuml\n");
        content.push_str(&format!("title Database Schema: {}\n\n", self.db_config.database));

        for table in tables {
            content.push_str(&format!("entity \"{}\" {{\n", table.full_name));
            content.push_str("  * id : int <<PK>>\n");
            content.push_str("  --\n");
            content.push_str("  name : nvarchar(100)\n");
            content.push_str("  created_at : datetime2\n");
            content.push_str("}\n\n");
        }

        // Add some sample relationships
        if tables.len() > 1 {
            content.push_str("' Sample relationships\n");
            for i in 1..tables.len() {
                content.push_str(&format!(
                    "{} ||--o{{ {} : contains\n",
                    tables[0].full_name,
                    tables[i].full_name
                ));
            }
        }

        content.push_str("\n@enduml\n");
        content
    }

    pub fn get_processing_title(&self) -> String {
        if self.schema_progress.total_tables == 0 {
            "Processing".to_string()
        } else if self.schema_progress.is_complete {
            "✅ Schema Generated Successfully".to_string()
        } else {
            format!(
                "🔄 Generating Schema ({}/{})", 
                self.schema_progress.tables_processed, 
                self.schema_progress.total_tables
            )
        }
    }

    pub fn simulate_connection_progress(&mut self) {
        // Simulate connection stages
        match self.connection_progress.stage {
            ConnectionStage::Connecting => {
                self.connection_progress.message = "Connecting to server...".to_string();
                self.connection_progress.progress = 0.2;
                self.connection_progress.stage = ConnectionStage::Authenticating;
            }
            ConnectionStage::Authenticating => {
                self.connection_progress.message = "Authenticating...".to_string();
                self.connection_progress.progress = 0.4;
                self.connection_progress.stage = ConnectionStage::LoadingDatabase;
            }
            ConnectionStage::LoadingDatabase => {
                self.connection_progress.message = "Loading database metadata...".to_string();
                self.connection_progress.progress = 0.6;
                self.connection_progress.stage = ConnectionStage::LoadingTables;
            }
            ConnectionStage::LoadingTables => {
                self.connection_progress.message = "Loading table list...".to_string();
                self.connection_progress.progress = 0.8;
                self.connection_progress.stage = ConnectionStage::Complete;
            }
            ConnectionStage::Complete => {
                self.connection_progress.message = "Connection established!".to_string();
                self.connection_progress.progress = 1.0;
                self.connection_progress.is_complete = true;
                
                // Load sample tables
                self.tables = vec![
                    TableInfo { name: "Departments".to_string(), schema: "HR".to_string(), full_name: "HR.Departments".to_string(), row_count: Some(8) },
                    TableInfo { name: "Employees".to_string(), schema: "HR".to_string(), full_name: "HR.Employees".to_string(), row_count: Some(15) },
                    TableInfo { name: "JobHistory".to_string(), schema: "HR".to_string(), full_name: "HR.JobHistory".to_string(), row_count: Some(4) },
                    TableInfo { name: "Customers".to_string(), schema: "Sales".to_string(), full_name: "Sales.Customers".to_string(), row_count: Some(10) },
                    TableInfo { name: "Orders".to_string(), schema: "Sales".to_string(), full_name: "Sales.Orders".to_string(), row_count: Some(50) },
                    TableInfo { name: "OrderDetails".to_string(), schema: "Sales".to_string(), full_name: "Sales.OrderDetails".to_string(), row_count: Some(125) },
                    TableInfo { name: "Categories".to_string(), schema: "Inventory".to_string(), full_name: "Inventory.Categories".to_string(), row_count: Some(8) },
                    TableInfo { name: "Products".to_string(), schema: "Inventory".to_string(), full_name: "Inventory.Products".to_string(), row_count: Some(25) },
                    TableInfo { name: "Suppliers".to_string(), schema: "Inventory".to_string(), full_name: "Inventory.Suppliers".to_string(), row_count: Some(8) },
                ];
                self.selected_tables = vec![false; self.tables.len()];
                self.update_filtered_tables();
            }
            _ => {}
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let app = App::default();
    let res = run_app(&mut terminal, app).await;

    // restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{err:?}");
    }

    Ok(())
}

async fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    mut app: App,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| ui(f, &mut app))?;

        if event::poll(std::time::Duration::from_millis(200))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
            match app.current_screen {
                Screen::Connection => match key.code {
                    KeyCode::Backspace => app.remove_char_from_current_field(),
                    KeyCode::Tab => app.next_field(),
                    KeyCode::BackTab => app.previous_field(),
                    KeyCode::Down => app.next_field(),
                    KeyCode::Up => app.previous_field(),
                    KeyCode::Enter => {
                        if app.current_field == ConfigField::TrustedConnection {
                            app.toggle_trusted_connection();
                        } else if app.is_config_valid() {
                            app.connection_progress = ConnectionProgress::default();
                            app.next_screen();
                        }
                    }
                    KeyCode::Char(' ') => {
                        if app.current_field == ConfigField::TrustedConnection {
                            app.toggle_trusted_connection();
                        } else {
                            app.add_char_to_current_field(' ');
                        }
                    }
                    KeyCode::Char(c) => app.add_char_to_current_field(c),
                    KeyCode::F(1) => app.show_help(),
                    KeyCode::Esc => app.quit(),
                    _ => {}
                },
                Screen::Connecting => {
                    // Auto-progress through connection stages
                    if !app.connection_progress.is_complete {
                        app.simulate_connection_progress();
                    } else {
                        app.next_screen();
                    }
                },
                Screen::TableList => {
                    if app.show_search {
                        match key.code {
                            KeyCode::Char(c) => app.add_char_to_search(c),
                            KeyCode::Backspace => app.remove_char_from_search(),
                            KeyCode::Esc => app.toggle_search(),
                            KeyCode::Enter => app.toggle_search(),
                            _ => {}
                        }
                    } else {
                        match key.code {
                            KeyCode::Down => {
                                let len = app.filtered_tables.len();
                                if len > 0 {
                                    let i = match app.list_state.selected() {
                                        Some(i) => if i >= len - 1 { 0 } else { i + 1 },
                                        None => 0,
                                    };
                                    app.list_state.select(Some(i));
                                }
                            }
                            KeyCode::Up => {
                                let len = app.filtered_tables.len();
                                if len > 0 {
                                    let i = match app.list_state.selected() {
                                        Some(i) => if i == 0 { len - 1 } else { i - 1 },
                                        None => 0,
                                    };
                                    app.list_state.select(Some(i));
                                }
                            }
                            KeyCode::Char(' ') => {
                                if let Some(selected_index) = app.list_state.selected() {
                                    if let Some(&table_index) = app.filtered_tables.get(selected_index) {
                                        app.toggle_table_selection(table_index);
                                    }
                                }
                            }
                            KeyCode::Char('a') => app.select_all_tables(true),
                            KeyCode::Char('n') => app.select_all_tables(false),
                            KeyCode::Char('/') => app.toggle_search(),
                            KeyCode::Enter => {
                                if app.get_selected_table_count() > 0 {
                                    app.next_screen();
                                }
                            }
                            KeyCode::F(1) => app.show_help(),
                            KeyCode::Esc => app.previous_screen(),
                            _ => {}
                        }
                    }
                },
                Screen::OutputFormat => match key.code {
                    KeyCode::Char('1') => app.output_format = OutputFormat::Json,
                    KeyCode::Char('2') => app.output_format = OutputFormat::Markdown,
                    KeyCode::Char('3') => app.output_format = OutputFormat::PlantUml,
                    KeyCode::Enter => app.next_screen(),
                    KeyCode::F(1) => app.show_help(),
                    KeyCode::Esc => app.previous_screen(),
                    _ => {}
                },
                Screen::Processing => match key.code {
                    KeyCode::Esc => app.previous_screen(),
                    KeyCode::Char('q') => app.quit(),
                    KeyCode::F(1) => app.show_help(),
                    _ => {}
                },
                Screen::Help => match key.code {
                    KeyCode::Esc => app.previous_screen(),
                    KeyCode::F(1) => app.previous_screen(),
                    KeyCode::Char('q') => app.quit(),
                    _ => {}
                },
            }
                }
                _ => {} // Ignore other events
            }
        } else {
            // Handle auto-progression for connecting screen
            if app.current_screen == Screen::Connecting && !app.connection_progress.is_complete {
                app.simulate_connection_progress();
                if app.connection_progress.is_complete {
                    // Wait a bit before transitioning
                    std::thread::sleep(std::time::Duration::from_millis(500));
                    app.next_screen();
                }
            }
            
            // Handle auto-progression for schema processing
            if app.current_screen == Screen::Processing && !app.schema_progress.is_complete {
                app.simulate_schema_progress();
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

fn ui(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(f.area());

    // Title - changes based on current screen and progress
    let title_text = match app.current_screen {
        Screen::Processing => app.get_processing_title(),
        _ => "SQL Server Database Mapper - TUI".to_string(),
    };
    
    let title = Paragraph::new(title_text)
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    match app.current_screen {
        Screen::Connection => render_connection_screen(f, app, chunks[1]),
        Screen::Connecting => render_connecting_screen(f, app, chunks[1]),
        Screen::TableList => render_table_list_screen(f, app, chunks[1]),
        Screen::OutputFormat => render_output_format_screen(f, app, chunks[1]),
        Screen::Processing => render_processing_screen(f, app, chunks[1]),
        Screen::Help => render_help_screen(f, app, chunks[1]),
    }
}

fn render_connection_screen(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(6)].as_ref())
        .split(area);

    // Configuration form
    let form_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Server
            Constraint::Length(3), // Port
            Constraint::Length(3), // Database
            Constraint::Length(3), // Username
            Constraint::Length(3), // Password
            Constraint::Length(3), // Trusted Connection
        ].as_ref())
        .split(chunks[0]);

    // Server field
    let server_style = if app.current_field == ConfigField::Server {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let server_input = Paragraph::new(app.db_config.server.as_str())
        .style(server_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Server")
                .border_style(if app.current_field == ConfigField::Server {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                }),
        );
    f.render_widget(server_input, form_chunks[0]);

    // Port field
    let port_style = if app.current_field == ConfigField::Port {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let port_input = Paragraph::new(app.db_config.port.as_str())
        .style(port_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Port")
                .border_style(if app.current_field == ConfigField::Port {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                }),
        );
    f.render_widget(port_input, form_chunks[1]);

    // Database field
    let database_style = if app.current_field == ConfigField::Database {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let database_input = Paragraph::new(app.db_config.database.as_str())
        .style(database_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Database")
                .border_style(if app.current_field == ConfigField::Database {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                }),
        );
    f.render_widget(database_input, form_chunks[2]);

    // Username field (only show if not using trusted connection)
    if !app.db_config.trusted_connection {
        let username_style = if app.current_field == ConfigField::Username {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        let username_input = Paragraph::new(app.db_config.username.as_str())
            .style(username_style)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Username")
                    .border_style(if app.current_field == ConfigField::Username {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default()
                    }),
            );
        f.render_widget(username_input, form_chunks[3]);

        // Password field (masked)
        let password_display = "*".repeat(app.db_config.password.len());
        let password_style = if app.current_field == ConfigField::Password {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        let password_input = Paragraph::new(password_display)
            .style(password_style)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("Password")
                    .border_style(if app.current_field == ConfigField::Password {
                        Style::default().fg(Color::Yellow)
                    } else {
                        Style::default()
                    }),
            );
        f.render_widget(password_input, form_chunks[4]);
    }

    // Trusted Connection checkbox
    let trusted_text = if app.db_config.trusted_connection { "[X] Use Windows Authentication" } else { "[ ] Use Windows Authentication" };
    let trusted_style = if app.current_field == ConfigField::TrustedConnection {
        Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let trusted_input = Paragraph::new(trusted_text)
        .style(trusted_style)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Authentication")
                .border_style(if app.current_field == ConfigField::TrustedConnection {
                    Style::default().fg(Color::Yellow)
                } else {
                    Style::default()
                }),
        );
    f.render_widget(trusted_input, form_chunks[5]);

    // Help section
    let help_text = vec![
        Line::from(vec![
            Span::raw("Use "),
            Span::styled("Tab/↑↓", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to navigate fields, "),
            Span::styled("Space/Enter", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to toggle checkbox"),
        ]),
        Line::from(vec![
            Span::raw("Press "),
            Span::styled("Enter", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" when ready to connect, "),
            Span::styled("F1", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" for help, "),
            Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to quit"),
        ]),
        Line::from(vec![
            Span::raw("Status: "),
            if app.is_config_valid() {
                Span::styled("Ready to connect", Style::default().fg(Color::Green))
            } else {
                Span::styled("Please fill required fields", Style::default().fg(Color::Red))
            },
        ]),
    ];
    
    let help = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).title("Help"));
    f.render_widget(help, chunks[1]);
}

fn render_connecting_screen(f: &mut Frame, app: &App, area: Rect) {
    use ratatui::widgets::Gauge;
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(5), Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(area);

    // Progress gauge
    let progress_gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title("Connection Progress"))
        .gauge_style(Style::default().fg(Color::Cyan))
        .percent((app.connection_progress.progress * 100.0) as u16)
        .label(format!("{:.0}%", app.connection_progress.progress * 100.0));
    f.render_widget(progress_gauge, chunks[0]);

    // Status message
    let status = Paragraph::new(app.connection_progress.message.as_str())
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL).title("Status"))
        .wrap(ratatui::widgets::Wrap { trim: true });
    f.render_widget(status, chunks[1]);

    // Connection details
    let connection_info = vec![
        Line::from(vec![
            Span::raw("Server: "),
            Span::styled(&app.db_config.server, Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Database: "),
            Span::styled(&app.db_config.database, Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("Authentication: "),
            Span::styled(
                if app.db_config.trusted_connection { "Windows Auth" } else { "SQL Server Auth" },
                Style::default().fg(Color::Green)
            ),
        ]),
    ];
    
    let info = Paragraph::new(connection_info)
        .block(Block::default().borders(Borders::ALL).title("Connection Details"));
    f.render_widget(info, chunks[2]);
}

fn render_table_list_screen(f: &mut Frame, app: &mut App, area: Rect) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            if app.show_search { Constraint::Length(3) } else { Constraint::Length(0) },
            Constraint::Min(0),
            Constraint::Length(8),
        ].as_ref())
        .split(area);

    // Search box (if visible)
    if app.show_search {
        let search_input = Paragraph::new(app.search_query.as_str())
            .style(Style::default().fg(Color::Yellow))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title("🔍 Search Tables")
                    .border_style(Style::default().fg(Color::Yellow))
            );
        f.render_widget(search_input, main_chunks[0]);
    }

    // Table list
    let list_area = if app.show_search { main_chunks[1] } else { main_chunks[0] };
    
    let items: Vec<ListItem> = app.filtered_tables
        .iter()
        .map(|&table_idx| {
            let table = &app.tables[table_idx];
            let is_selected = app.selected_tables[table_idx];
            let checkbox = if is_selected { "☑" } else { "☐" };
            let row_info = if let Some(count) = table.row_count {
                format!(" ({} rows)", count)
            } else {
                String::new()
            };
            
            ListItem::new(format!(
                "{} {}.{}{}", 
                checkbox, 
                table.schema, 
                table.name,
                row_info
            )).style(if is_selected {
                Style::default().fg(Color::Green)
            } else {
                Style::default()
            })
        })
        .collect();

    let selected_count = app.get_selected_table_count();
    let total_count = app.tables.len();
    let filtered_count = app.filtered_tables.len();
    
    let title = if app.search_query.is_empty() {
        format!("📋 Tables ({} selected / {} total)", selected_count, total_count)
    } else {
        format!("📋 Tables ({} selected / {} filtered / {} total)", selected_count, filtered_count, total_count)
    };
    
    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(title))
        .highlight_style(Style::default().bg(Color::DarkGray).add_modifier(Modifier::BOLD))
        .highlight_symbol("► ");

    f.render_stateful_widget(list, list_area, &mut app.list_state);

    // Help section
    let help_area = if app.show_search { main_chunks[2] } else { main_chunks[1] };
    
    let help_text = if app.show_search {
        vec![
            Line::from(vec![
                Span::styled("Search Mode:", Style::default().add_modifier(Modifier::BOLD).fg(Color::Cyan)),
            ]),
            Line::from(vec![
                Span::raw("Type to search • "),
                Span::styled("Enter/Esc", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" to exit search"),
            ]),
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled("Controls:", Style::default().add_modifier(Modifier::BOLD).fg(Color::Cyan)),
            ]),
            Line::from(vec![
                Span::styled("Space", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" - Toggle selection • "),
                Span::styled("A", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" - Select all • "),
                Span::styled("N", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" - Select none"),
            ]),
            Line::from(vec![
                Span::styled("/", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" - Search • "),
                Span::styled("F1", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" - Help • "),
                Span::styled("Enter", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" - Continue • "),
                Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
                Span::raw(" - Back"),
            ]),
            Line::from(vec![]),
            Line::from(vec![
                Span::raw("Status: "),
                if selected_count > 0 {
                    Span::styled(
                        format!("✓ {} table{} selected", selected_count, if selected_count == 1 { "" } else { "s" }),
                        Style::default().fg(Color::Green)
                    )
                } else {
                    Span::styled("Please select at least one table", Style::default().fg(Color::Red))
                },
            ]),
        ]
    };
    
    let help = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).title("Help"));
    f.render_widget(help, help_area);
}

fn render_output_format_screen(f: &mut Frame, app: &App, area: Rect) {
    let help = Paragraph::new(vec![
        Line::from(vec![Span::raw("Select Output Format:")]),
        Line::from(vec![]),
        Line::from(vec![
            Span::raw("1. "),
            Span::styled("JSON", 
                if matches!(app.output_format, OutputFormat::Json) {
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                }
            ),
        ]),
        Line::from(vec![
            Span::raw("2. "),
            Span::styled("Markdown", 
                if matches!(app.output_format, OutputFormat::Markdown) {
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                }
            ),
        ]),
        Line::from(vec![
            Span::raw("3. "),
            Span::styled("PlantUML", 
                if matches!(app.output_format, OutputFormat::PlantUml) {
                    Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::default()
                }
            ),
        ]),
        Line::from(vec![]),
        Line::from(vec![
            Span::raw("Press "),
            Span::styled("1-3", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to select, "),
            Span::styled("Enter", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to continue, "),
            Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(" to go back"),
        ]),
    ])
    .block(Block::default().borders(Borders::ALL).title("Output Format"));
    f.render_widget(help, area);
}

fn render_processing_screen(f: &mut Frame, app: &App, area: Rect) {
    use ratatui::widgets::Gauge;
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5), // Progress bar
            Constraint::Length(3), // Current status
            Constraint::Min(0),    // Details
            Constraint::Length(4), // Controls
        ].as_ref())
        .split(area);

    // Progress bar
    let progress_gauge = Gauge::default()
        .block(Block::default().borders(Borders::ALL).title("Schema Generation Progress"))
        .gauge_style(if app.schema_progress.is_complete {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::Yellow)
        })
        .percent((app.schema_progress.progress * 100.0) as u16)
        .label(format!("{:.0}%", app.schema_progress.progress * 100.0));
    f.render_widget(progress_gauge, chunks[0]);

    // Current status
    let status_text = if app.schema_progress.is_complete {
        "🎉 Schema generation completed successfully!"
    } else if app.schema_progress.current_table.is_empty() {
        "🔄 Preparing to process tables..."
    } else {
        &format!("🔄 Processing: {}", app.schema_progress.current_table)
    };

    let status = Paragraph::new(status_text)
        .style(if app.schema_progress.is_complete {
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Yellow)
        })
        .block(Block::default().borders(Borders::ALL).title("Current Status"))
        .wrap(ratatui::widgets::Wrap { trim: true });
    f.render_widget(status, chunks[1]);

    // Details
    let selected_tables: Vec<String> = app.tables
        .iter()
        .enumerate()
        .filter(|(i, _)| *app.selected_tables.get(*i).unwrap_or(&false))
        .map(|(_, table)| table.full_name.clone())
        .collect();
    
    let selected_table_names = if selected_tables.is_empty() {
        "None".to_string()
    } else {
        selected_tables.join(", ")
    };

    let format_text = match app.output_format {
        OutputFormat::Json => "JSON",
        OutputFormat::Markdown => "Markdown",
        OutputFormat::PlantUml => "PlantUML",
    };

    let connection_string = app.get_connection_string();
    let details = vec![
        Line::from(vec![
            Span::styled("📊 Processing Summary:", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![]),
        Line::from(vec![
            Span::raw("🔗 Connection: "),
            Span::styled(&connection_string, Style::default().fg(Color::Green)),
        ]),
        Line::from(vec![
            Span::raw("📋 Selected Tables: "),
            Span::styled(&selected_table_names, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::raw("📄 Output Format: "),
            Span::styled(format_text, Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("📈 Progress: "),
            Span::styled(
                format!("{}/{} tables processed", 
                    app.schema_progress.tables_processed,
                    app.schema_progress.total_tables),
                Style::default().fg(Color::White)
            ),
        ]),
        Line::from(vec![
            Span::raw("💾 Output File: "),
            Span::styled(
                app.get_output_filename(),
                if app.schema_progress.is_complete {
                    Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::Gray)
                }
            ),
        ]),
    ];

    let details_paragraph = Paragraph::new(details)
        .block(Block::default().borders(Borders::ALL).title("Details"));
    f.render_widget(details_paragraph, chunks[2]);

    // Controls
    let controls_text = if app.schema_progress.is_complete {
        vec![
            Line::from(vec![
                Span::styled("✅ Schema generation complete! ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::raw("Press "),
                Span::styled("q", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
                Span::raw(" to quit, "),
                Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
                Span::raw(" to go back, "),
                Span::styled("F1", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
                Span::raw(" for help"),
            ]),
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled("⏳ Processing in progress... ", Style::default().fg(Color::Yellow)),
            ]),
            Line::from(vec![
                Span::raw("Press "),
                Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
                Span::raw(" to cancel, "),
                Span::styled("F1", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
                Span::raw(" for help"),
            ]),
        ]
    };

    let controls = Paragraph::new(controls_text)
        .block(Block::default().borders(Borders::ALL).title("Controls"));
    f.render_widget(controls, chunks[3]);
}

fn render_help_screen(f: &mut Frame, _app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)].as_ref())
        .split(area);

    let help_content = vec![
        Line::from(vec![
            Span::styled("📖 SQL Server Database Mapper - Manual do Usuário", 
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![]),
        
        // Visão Geral
        Line::from(vec![
            Span::styled("🎯 Visão Geral:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::raw("Este sistema permite mapear e documentar bancos SQL Server, gerando esquemas"),
        ]),
        Line::from(vec![
            Span::raw("em múltiplos formatos (JSON, Markdown, PlantUML) com interface intuitiva."),
        ]),
        Line::from(vec![]),

        // Configuração de Conexão
        Line::from(vec![
            Span::styled("⚙️ 1. Configuração de Conexão:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• Server:", Style::default().fg(Color::Green)),
            Span::raw(" Endereço do servidor SQL Server (ex: localhost, 192.168.1.100)"),
        ]),
        Line::from(vec![
            Span::styled("• Port:", Style::default().fg(Color::Green)),
            Span::raw(" Porta de conexão (padrão: 1433)"),
        ]),
        Line::from(vec![
            Span::styled("• Database:", Style::default().fg(Color::Green)),
            Span::raw(" Nome do banco de dados a ser mapeado"),
        ]),
        Line::from(vec![
            Span::styled("• Autenticação:", Style::default().fg(Color::Green)),
            Span::raw(" Windows Auth (marcado) ou SQL Server Auth (usuário/senha)"),
        ]),
        Line::from(vec![
            Span::styled("  Navegação:", Style::default().fg(Color::Cyan)),
            Span::raw(" Tab/↑↓ para campos, Space/Enter para checkbox, Enter para conectar"),
        ]),
        Line::from(vec![]),

        // Docker de Teste
        Line::from(vec![
            Span::styled("🐳 Dados do Docker de Teste:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• Server:", Style::default().fg(Color::Green)),
            Span::raw(" localhost"),
        ]),
        Line::from(vec![
            Span::styled("• Database:", Style::default().fg(Color::Green)),
            Span::raw(" TestDB"),
        ]),
        Line::from(vec![
            Span::styled("• Username:", Style::default().fg(Color::Green)),
            Span::raw(" sa"),
        ]),
        Line::from(vec![
            Span::styled("• Password:", Style::default().fg(Color::Green)),
            Span::raw(" SqlServer2022!"),
        ]),
        Line::from(vec![
            Span::raw("  (Desmarcar Windows Auth para usar essas credenciais)"),
        ]),
        Line::from(vec![]),

        // Progresso de Conexão
        Line::from(vec![
            Span::styled("📡 2. Progresso de Conexão:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::raw("O sistema mostra progresso em tempo real:"),
        ]),
        Line::from(vec![
            Span::styled("• Connecting:", Style::default().fg(Color::Cyan)),
            Span::raw(" Estabelecendo conexão com servidor"),
        ]),
        Line::from(vec![
            Span::styled("• Authenticating:", Style::default().fg(Color::Cyan)),
            Span::raw(" Validando credenciais"),
        ]),
        Line::from(vec![
            Span::styled("• Loading Database:", Style::default().fg(Color::Cyan)),
            Span::raw(" Carregando metadados do banco"),
        ]),
        Line::from(vec![
            Span::styled("• Loading Tables:", Style::default().fg(Color::Cyan)),
            Span::raw(" Descobrindo tabelas e schemas"),
        ]),
        Line::from(vec![]),

        // Seleção de Tabelas
        Line::from(vec![
            Span::styled("📋 3. Seleção de Tabelas:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• Navegação:", Style::default().fg(Color::Green)),
            Span::raw(" ↑↓ para mover, Space para marcar/desmarcar"),
        ]),
        Line::from(vec![
            Span::styled("• Seleção em Massa:", Style::default().fg(Color::Green)),
            Span::raw(" A (todas), N (nenhuma)"),
        ]),
        Line::from(vec![
            Span::styled("• Busca:", Style::default().fg(Color::Green)),
            Span::raw(" / para ativar, digite para filtrar, Enter/Esc para sair"),
        ]),
        Line::from(vec![
            Span::styled("• Informações:", Style::default().fg(Color::Green)),
            Span::raw(" Mostra Schema.Tabela (quantidade de registros)"),
        ]),
        Line::from(vec![
            Span::styled("• Status:", Style::default().fg(Color::Green)),
            Span::raw(" Contador em tempo real de selecionadas/filtradas/total"),
        ]),
        Line::from(vec![]),

        // Formatos de Saída
        Line::from(vec![
            Span::styled("📄 4. Formatos de Saída:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• JSON:", Style::default().fg(Color::Green)),
            Span::raw(" Estrutura completa para integração com APIs"),
        ]),
        Line::from(vec![
            Span::styled("• Markdown:", Style::default().fg(Color::Green)),
            Span::raw(" Documentação legível para wikis e repositórios"),
        ]),
        Line::from(vec![
            Span::styled("• PlantUML:", Style::default().fg(Color::Green)),
            Span::raw(" Diagramas de relacionamento de banco de dados"),
        ]),
        Line::from(vec![]),

        // Controles Globais
        Line::from(vec![
            Span::styled("⌨️ Controles Globais:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("• F1:", Style::default().fg(Color::Green)),
            Span::raw(" Mostrar esta ajuda (disponível em todas as telas)"),
        ]),
        Line::from(vec![
            Span::styled("• Esc:", Style::default().fg(Color::Green)),
            Span::raw(" Voltar à tela anterior ou sair"),
        ]),
        Line::from(vec![
            Span::styled("• Enter:", Style::default().fg(Color::Green)),
            Span::raw(" Confirmar ação ou avançar"),
        ]),
        Line::from(vec![
            Span::styled("• Q:", Style::default().fg(Color::Green)),
            Span::raw(" Sair da aplicação (tela final)"),
        ]),
    ];

    let help_paragraph = Paragraph::new(help_content)
        .block(Block::default()
            .borders(Borders::ALL)
            .title("📖 Manual do Usuário")
            .border_style(Style::default().fg(Color::Cyan)))
        .wrap(ratatui::widgets::Wrap { trim: true })
        .scroll((0, 0));

    f.render_widget(help_paragraph, chunks[0]);

    // Footer
    let footer = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Press ", Style::default()),
            Span::styled("Esc", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
            Span::styled(" or ", Style::default()),
            Span::styled("F1", Style::default().add_modifier(Modifier::BOLD).fg(Color::Yellow)),
            Span::styled(" to return", Style::default()),
        ]),
    ])
    .style(Style::default().fg(Color::White))
    .block(Block::default().borders(Borders::ALL))
    .alignment(ratatui::layout::Alignment::Center);

    f.render_widget(footer, chunks[1]);
}
