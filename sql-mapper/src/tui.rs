use ratatui::{
    backend::CrosstermBackend,
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    },
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{
        Block, Borders, Clear, List, ListItem, ListState, Paragraph, Scrollbar,
        ScrollbarOrientation, ScrollbarState, Wrap,
    },
    Frame, Terminal,
};
use std::io;

use crate::config::{Config, DatabaseConfig};
use crate::db::DbMapper;
use crate::output::OutputGenerator;
use crate::{Database, Schema, Table};
use std::path::Path;

#[derive(Debug, Clone)]
enum AppState {
    MainMenu,
    ConnectionForm,
    DatabaseView,
    SchemaView(Schema),
    TableView(Table),
    ExportMenu,
    ExportResults(Vec<String>),
}

#[derive(Debug)]
struct ConnectionForm {
    server: String,
    database: String,
    username: String,
    password: String,
    port: String,
    current_field: usize,
}

impl Default for ConnectionForm {
    fn default() -> Self {
        Self {
            server: "localhost".to_string(),
            database: "TestDB".to_string(),
            username: "sa".to_string(),
            password: "SqlServer2022!".to_string(),
            port: "1433".to_string(),
            current_field: 0,
        }
    }
}

pub struct TuiApp {
    config: Config,
    current_db: Option<Database>,
    state: AppState,
    list_state: ListState,
    connection_form: ConnectionForm,
    message: Option<String>,
    scroll_offset: usize,
}

impl TuiApp {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            current_db: None,
            state: AppState::MainMenu,
            list_state: ListState::default(),
            connection_form: ConnectionForm::default(),
            message: None,
            scroll_offset: 0,
        }
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        // Terminal setup
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let result = self.run_app(&mut terminal);

        // Restore terminal
        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        terminal.show_cursor()?;

        if let Err(err) = result {
            println!("{:?}", err);
        }

        Ok(())
    }

    fn run_app<B>(&mut self, terminal: &mut Terminal<B>) -> io::Result<()>
    where
        B: ratatui::backend::Backend,
    {
        loop {
            terminal.draw(|f| self.ui(f))?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match self.handle_key(key.code) {
                        Ok(should_quit) => {
                            if should_quit {
                                break;
                            }
                        }
                        Err(e) => {
                            self.message = Some(format!("Error: {}", e));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn ui(&mut self, f: &mut Frame) {
        let size = f.area();

        match &self.state.clone() {
            AppState::MainMenu => self.draw_main_menu(f, size),
            AppState::ConnectionForm => self.draw_connection_form(f, size),
            AppState::DatabaseView => self.draw_database_view(f, size),
            AppState::SchemaView(schema) => self.draw_schema_view(f, size, &schema),
            AppState::TableView(table) => self.draw_table_view(f, size, &table),
            AppState::ExportMenu => self.draw_export_menu(f, size),
            AppState::ExportResults(results) => self.draw_export_results(f, size, &results),
        }

        // Draw message popup if exists
        if let Some(ref message) = self.message {
            self.draw_message_popup(f, size, message);
        }
    }

    fn draw_main_menu(&mut self, f: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("SQL Server Database Mapper")
            .borders(Borders::ALL)
            .style(Style::default().fg(Color::White));

        let items = vec![
            ListItem::new("Connect to Database"),
            ListItem::new("View Current Database"),
            ListItem::new("Export Database"),
            ListItem::new("About"),
            ListItem::new("Quit"),
        ];

        let list = List::new(items)
            .block(block)
            .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
            .highlight_symbol(">> ");

        f.render_stateful_widget(list, area, &mut self.list_state);
    }

    fn draw_connection_form(&mut self, f: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("Connect to SQL Server")
            .borders(Borders::ALL);

        let inner = block.inner(area);
        f.render_widget(block, area);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(0),
            ])
            .split(inner);

        let fields = [
            ("Server", &self.connection_form.server),
            ("Database", &self.connection_form.database),
            ("Username", &self.connection_form.username),
            ("Password", &"*".repeat(self.connection_form.password.len())),
            ("Port", &self.connection_form.port),
        ];

        for (i, (label, value)) in fields.iter().enumerate() {
            let style = if i == self.connection_form.current_field {
                Style::default().bg(Color::Yellow).fg(Color::Black)
            } else {
                Style::default()
            };

            let paragraph = Paragraph::new(format!("{}: {}", label, value))
                .style(style)
                .block(Block::default().borders(Borders::ALL));

            f.render_widget(paragraph, chunks[i]);
        }

        let help = Paragraph::new("Tab/Shift+Tab: Navigate fields | Enter: Connect | Esc: Back")
            .style(Style::default().fg(Color::Gray))
            .alignment(Alignment::Center);

        f.render_widget(help, chunks[5]);
    }

    fn draw_database_view(&mut self, f: &mut Frame, area: Rect) {
        if let Some(ref database) = self.current_db {
            let block = Block::default()
                .title(format!("Database: {}", database.name))
                .borders(Borders::ALL);

            let schemas_with_tables: Vec<&Schema> = database
                .schemas
                .iter()
                .filter(|s| !s.tables.is_empty())
                .collect();

            let items: Vec<ListItem> = schemas_with_tables
                .iter()
                .map(|schema| {
                    ListItem::new(format!("{} ({} tables)", schema.name, schema.tables.len()))
                })
                .collect();

            let list = List::new(items)
                .block(block)
                .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
                .highlight_symbol(">> ");

            f.render_stateful_widget(list, area, &mut self.list_state);
        } else {
            let paragraph = Paragraph::new("No database connected")
                .block(Block::default().title("Database View").borders(Borders::ALL))
                .alignment(Alignment::Center);

            f.render_widget(paragraph, area);
        }
    }

    fn draw_schema_view(&mut self, f: &mut Frame, area: Rect, schema: &Schema) {
        let block = Block::default()
            .title(format!("Schema: {}", schema.name))
            .borders(Borders::ALL);

        let items: Vec<ListItem> = schema
            .tables
            .iter()
            .map(|table| {
                ListItem::new(format!("{} ({} columns)", table.name, table.columns.len()))
            })
            .collect();

        let list = List::new(items)
            .block(block)
            .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
            .highlight_symbol(">> ");

        f.render_stateful_widget(list, area, &mut self.list_state);
    }

    fn draw_table_view(&mut self, f: &mut Frame, area: Rect, table: &Table) {
        let block = Block::default()
            .title(format!("Table: {}.{}", table.schema, table.name))
            .borders(Borders::ALL);

        let inner = block.inner(area);
        f.render_widget(block, area);

        let mut content = Vec::new();
        
        // Table header
        content.push(Line::from(vec![
            Span::styled(
                format!("Table: {}.{}", table.schema, table.name),
                Style::default().add_modifier(Modifier::BOLD),
            )
        ]));
        content.push(Line::from(""));

        // Columns
        content.push(Line::from(vec![
            Span::styled("COLUMNS:", Style::default().add_modifier(Modifier::BOLD))
        ]));
        
        for col in &table.columns {
            let type_str = if let Some(max_len) = col.max_length {
                format!("{}({})", col.data_type, max_len)
            } else {
                col.data_type.clone()
            };
            
            content.push(Line::from(vec![
                Span::raw(format!("  {} ", col.name)),
                Span::styled(type_str, Style::default().fg(Color::Cyan)),
                Span::raw(if col.is_nullable { " NULL" } else { " NOT NULL" }),
                if col.is_identity {
                    Span::styled(" IDENTITY", Style::default().fg(Color::Yellow))
                } else {
                    Span::raw("")
                },
            ]));
        }

        // Primary Keys
        if !table.primary_keys.is_empty() {
            content.push(Line::from(""));
            content.push(Line::from(vec![
                Span::styled("PRIMARY KEYS:", Style::default().add_modifier(Modifier::BOLD))
            ]));
            for pk in &table.primary_keys {
                content.push(Line::from(format!("  • {}: {}", pk.name, pk.columns.join(", "))));
            }
        }

        // Foreign Keys
        if !table.foreign_keys.is_empty() {
            content.push(Line::from(""));
            content.push(Line::from(vec![
                Span::styled("FOREIGN KEYS:", Style::default().add_modifier(Modifier::BOLD))
            ]));
            for fk in &table.foreign_keys {
                content.push(Line::from(format!(
                    "  • {} ({}) → {}.{} ({})",
                    fk.name, fk.column, fk.referenced_schema, fk.referenced_table, fk.referenced_column
                )));
            }
        }

        let text = Text::from(content);
        let paragraph = Paragraph::new(text)
            .wrap(Wrap { trim: true })
            .scroll((self.scroll_offset as u16, 0));

        f.render_widget(paragraph, inner);
    }

    fn draw_export_menu(&mut self, f: &mut Frame, area: Rect) {
        let block = Block::default()
            .title("Export Database")
            .borders(Borders::ALL);

        let items = vec![
            ListItem::new("JSON"),
            ListItem::new("Markdown Documentation"),
            ListItem::new("PlantUML Diagram"),
            ListItem::new("All Formats"),
        ];

        let list = List::new(items)
            .block(block)
            .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
            .highlight_symbol(">> ");

        f.render_stateful_widget(list, area, &mut self.list_state);
    }

    fn draw_export_results(&mut self, f: &mut Frame, area: Rect, results: &[String]) {
        let block = Block::default()
            .title("Export Results")
            .borders(Borders::ALL);

        let items: Vec<ListItem> = results
            .iter()
            .map(|result| {
                if result.starts_with('✓') {
                    ListItem::new(result.as_str()).style(Style::default().fg(Color::Green))
                } else {
                    ListItem::new(result.as_str()).style(Style::default().fg(Color::Red))
                }
            })
            .collect();

        let list = List::new(items).block(block);

        f.render_widget(list, area);
    }

    fn draw_message_popup(&self, f: &mut Frame, area: Rect, message: &str) {
        let popup_area = centered_rect(50, 20, area);
        
        f.render_widget(Clear, popup_area);
        
        let block = Block::default()
            .title("Message")
            .borders(Borders::ALL)
            .style(Style::default().bg(Color::DarkGray));

        let paragraph = Paragraph::new(message)
            .block(block)
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Center);

        f.render_widget(paragraph, popup_area);
    }

    fn handle_key(&mut self, key: KeyCode) -> anyhow::Result<bool> {
        // Global keys
        if let KeyCode::Esc = key {
            match &self.state {
                AppState::MainMenu => return Ok(true), // Quit
                AppState::ConnectionForm => {
                    self.state = AppState::MainMenu;
                    self.list_state.select(Some(0));
                }
                AppState::DatabaseView => {
                    self.state = AppState::MainMenu;
                    self.list_state.select(Some(1));
                }
                AppState::SchemaView(_) => {
                    self.state = AppState::DatabaseView;
                    self.list_state.select(Some(0));
                }
                AppState::TableView(_) => {
                    if let Some(ref db) = self.current_db {
                        if let Some(selected) = self.list_state.selected() {
                            let schemas_with_tables: Vec<&Schema> = db
                                .schemas
                                .iter()
                                .filter(|s| !s.tables.is_empty())
                                .collect();
                            
                            if let Some(schema) = schemas_with_tables.get(selected) {
                                self.state = AppState::SchemaView((*schema).clone());
                                self.list_state.select(Some(0));
                            }
                        }
                    }
                }
                AppState::ExportMenu => {
                    self.state = AppState::MainMenu;
                    self.list_state.select(Some(2));
                }
                AppState::ExportResults(_) => {
                    self.state = AppState::ExportMenu;
                    self.list_state.select(Some(0));
                }
            }
            self.message = None;
            return Ok(false);
        }

        // Clear message on any key
        if key != KeyCode::Esc {
            self.message = None;
        }

        match &self.state {
            AppState::MainMenu => self.handle_main_menu_key(key),
            AppState::ConnectionForm => self.handle_connection_form_key(key),
            AppState::DatabaseView => self.handle_database_view_key(key),
            AppState::SchemaView(schema) => self.handle_schema_view_key(key, schema.clone()),
            AppState::TableView(_) => self.handle_table_view_key(key),
            AppState::ExportMenu => self.handle_export_menu_key(key),
            AppState::ExportResults(_) => Ok(false), // Just wait for Esc
        }
    }

    fn handle_main_menu_key(&mut self, key: KeyCode) -> anyhow::Result<bool> {
        match key {
            KeyCode::Down => {
                let i = match self.list_state.selected() {
                    Some(i) => (i + 1) % 5,
                    None => 0,
                };
                self.list_state.select(Some(i));
            }
            KeyCode::Up => {
                let i = match self.list_state.selected() {
                    Some(i) => if i == 0 { 4 } else { i - 1 },
                    None => 0,
                };
                self.list_state.select(Some(i));
            }
            KeyCode::Enter => {
                match self.list_state.selected() {
                    Some(0) => {
                        self.state = AppState::ConnectionForm;
                        self.connection_form.current_field = 0;
                    }
                    Some(1) => {
                        if self.current_db.is_some() {
                            self.state = AppState::DatabaseView;
                            self.list_state.select(Some(0));
                        } else {
                            self.message = Some("No database connected. Please connect first.".to_string());
                        }
                    }
                    Some(2) => {
                        if self.current_db.is_some() {
                            self.state = AppState::ExportMenu;
                            self.list_state.select(Some(0));
                        } else {
                            self.message = Some("No database connected. Please connect first.".to_string());
                        }
                    }
                    Some(3) => {
                        self.message = Some("SQL Server Database Mapper v1.0.0\nA terminal-based tool for mapping SQL Server database schemas.".to_string());
                    }
                    Some(4) => return Ok(true), // Quit
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_connection_form_key(&mut self, key: KeyCode) -> anyhow::Result<bool> {
        match key {
            KeyCode::Tab => {
                self.connection_form.current_field = (self.connection_form.current_field + 1) % 5;
            }
            KeyCode::BackTab => {
                self.connection_form.current_field = if self.connection_form.current_field == 0 {
                    4
                } else {
                    self.connection_form.current_field - 1
                };
            }
            KeyCode::Enter => {
                self.handle_connection()?;
            }
            KeyCode::Backspace => {
                match self.connection_form.current_field {
                    0 => { self.connection_form.server.pop(); }
                    1 => { self.connection_form.database.pop(); }
                    2 => { self.connection_form.username.pop(); }
                    3 => { self.connection_form.password.pop(); }
                    4 => { self.connection_form.port.pop(); }
                    _ => {}
                }
            }
            KeyCode::Char(c) => {
                match self.connection_form.current_field {
                    0 => self.connection_form.server.push(c),
                    1 => self.connection_form.database.push(c),
                    2 => self.connection_form.username.push(c),
                    3 => self.connection_form.password.push(c),
                    4 => self.connection_form.port.push(c),
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_database_view_key(&mut self, key: KeyCode) -> anyhow::Result<bool> {
        if let Some(ref database) = self.current_db {
            let schemas_with_tables: Vec<&Schema> = database
                .schemas
                .iter()
                .filter(|s| !s.tables.is_empty())
                .collect();

            match key {
                KeyCode::Down => {
                    let i = match self.list_state.selected() {
                        Some(i) => (i + 1) % schemas_with_tables.len(),
                        None => 0,
                    };
                    self.list_state.select(Some(i));
                }
                KeyCode::Up => {
                    let i = match self.list_state.selected() {
                        Some(i) => if i == 0 { schemas_with_tables.len() - 1 } else { i - 1 },
                        None => 0,
                    };
                    self.list_state.select(Some(i));
                }
                KeyCode::Enter => {
                    if let Some(selected) = self.list_state.selected() {
                        if let Some(schema) = schemas_with_tables.get(selected) {
                            self.state = AppState::SchemaView((*schema).clone());
                            self.list_state.select(Some(0));
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(false)
    }

    fn handle_schema_view_key(&mut self, key: KeyCode, schema: Schema) -> anyhow::Result<bool> {
        match key {
            KeyCode::Down => {
                let i = match self.list_state.selected() {
                    Some(i) => (i + 1) % schema.tables.len(),
                    None => 0,
                };
                self.list_state.select(Some(i));
            }
            KeyCode::Up => {
                let i = match self.list_state.selected() {
                    Some(i) => if i == 0 { schema.tables.len() - 1 } else { i - 1 },
                    None => 0,
                };
                self.list_state.select(Some(i));
            }
            KeyCode::Enter => {
                if let Some(selected) = self.list_state.selected() {
                    if let Some(table) = schema.tables.get(selected) {
                        self.state = AppState::TableView(table.clone());
                        self.scroll_offset = 0;
                    }
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_table_view_key(&mut self, key: KeyCode) -> anyhow::Result<bool> {
        match key {
            KeyCode::Down | KeyCode::Char('j') => {
                self.scroll_offset = self.scroll_offset.saturating_add(1);
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.scroll_offset = self.scroll_offset.saturating_sub(1);
            }
            KeyCode::PageDown => {
                self.scroll_offset = self.scroll_offset.saturating_add(10);
            }
            KeyCode::PageUp => {
                self.scroll_offset = self.scroll_offset.saturating_sub(10);
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_export_menu_key(&mut self, key: KeyCode) -> anyhow::Result<bool> {
        match key {
            KeyCode::Down => {
                let i = match self.list_state.selected() {
                    Some(i) => (i + 1) % 4,
                    None => 0,
                };
                self.list_state.select(Some(i));
            }
            KeyCode::Up => {
                let i = match self.list_state.selected() {
                    Some(i) => if i == 0 { 3 } else { i - 1 },
                    None => 0,
                };
                self.list_state.select(Some(i));
            }
            KeyCode::Enter => {
                if let Some(ref database) = self.current_db {
                    let results = match self.list_state.selected() {
                        Some(0) => vec![self.export_json(database)],
                        Some(1) => vec![self.export_markdown(database)],
                        Some(2) => vec![self.export_plantuml(database)],
                        Some(3) => vec![
                            self.export_json(database),
                            self.export_markdown(database),
                            self.export_plantuml(database),
                        ],
                        _ => vec![],
                    };
                    
                    self.state = AppState::ExportResults(results);
                }
            }
            _ => {}
        }
        Ok(false)
    }

    fn handle_connection(&mut self) -> anyhow::Result<()> {
        let port = self.connection_form.port.parse::<u16>().unwrap_or(1433);
        
        let rt = tokio::runtime::Runtime::new()?;
        
        match rt.block_on(async {
            let config = DatabaseConfig {
                server: self.connection_form.server.clone(),
                port,
                database: self.connection_form.database.clone(),
                username: self.connection_form.username.clone(),
                password: self.connection_form.password.clone(),
                trust_cert: true,
            };
            let mut mapper = DbMapper::new(&config).await?;
            mapper.map_database().await
        }) {
            Ok(db_schema) => {
                self.current_db = Some(db_schema.clone());
                self.state = AppState::MainMenu;
                self.list_state.select(Some(1));
                self.message = Some(format!(
                    "Successfully connected to database: {}\nFound {} schemas",
                    db_schema.name,
                    db_schema.schemas.len()
                ));
            }
            Err(e) => {
                self.message = Some(format!("Connection failed: {}", e));
            }
        }

        Ok(())
    }

    fn export_json(&self, database: &Database) -> String {
        let rt = tokio::runtime::Runtime::new().unwrap();
        match rt.block_on(OutputGenerator::generate(database, "output", &["json".to_string()])) {
            Ok(_) => format!("✓ JSON: output/database_schema.json"),
            Err(e) => format!("✗ JSON: {}", e),
        }
    }

    fn export_markdown(&self, database: &Database) -> String {
        let rt = tokio::runtime::Runtime::new().unwrap();
        match rt.block_on(OutputGenerator::generate(database, "output", &["markdown".to_string()])) {
            Ok(_) => format!("✓ Markdown: output/database_documentation.md"),
            Err(e) => format!("✗ Markdown: {}", e),
        }
    }

    fn export_plantuml(&self, database: &Database) -> String {
        let rt = tokio::runtime::Runtime::new().unwrap();
        match rt.block_on(OutputGenerator::generate(database, "output", &["plantuml".to_string()])) {
            Ok(_) => format!("✓ PlantUML: output/database_diagram.puml"),
            Err(e) => format!("✗ PlantUML: {}", e),
        }
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}