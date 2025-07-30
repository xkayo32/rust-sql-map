# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

SQL Server Database Mapper - A multi-interface tool for documenting SQL Server database structures. Supports CLI, TUI (Terminal UI), and web interfaces, generating documentation in JSON, Markdown, and PlantUML formats.

## Development Commands

### Quick Start
```bash
# Root directory - main CLI tool
cd sql-mapper
cargo run

# TUI interface
cargo run --bin sql-mapper-tui

# Web interface (requires two terminals)
# Terminal 1 - Backend (http://localhost:8080)
cd sql-mapper/web/backend && cargo run

# Terminal 2 - Frontend (http://localhost:3000) 
cd sql-mapper/web/frontend && npm start
```

### Using Make (Linux/macOS)
```bash
cd sql-mapper

# Install all dependencies (Rust + Node.js)
make install

# Build all components
make build

# Run CLI version
make run-cli

# Run web interface (backend + frontend simultaneously)
make run-web

# Individual components
make run-backend   # API server only
make run-frontend  # React app only

# Clean build artifacts
make clean
```

### Testing Environment
```bash
cd sql-mapper

# Windows - Start test SQL Server container
init-test-db.bat

# Linux/macOS - Start test SQL Server container  
./init-test-db.sh

# Stop test environment
init-test-db.bat stop  # Windows
./init-test-db.sh stop # Linux/macOS

# Clean test environment (removes volumes)
init-test-db.bat clean  # Windows
./init-test-db.sh clean # Linux/macOS
```

### Frontend Development
```bash
cd sql-mapper/web/frontend

# Start development server
npm start

# Build for production
npm run build

# Run tests
npm test
```

## Architecture

### Multi-Interface Design
- **CLI** (`src/main.rs`): Command-line interface for batch processing
- **TUI** (`src/main_tui.rs`): Interactive terminal interface using ratatui
- **Web** (`web/`): Full-stack web application with REST API

### Core Library Structure (`sql-mapper/src/`)
- **`lib.rs`**: Public API exports
- **`config/`**: TOML configuration handling for database connections
- **`db/`**: SQL Server connection and metadata extraction using Tiberius
- **`models/`**: Data structures for database schema representation
- **`output/`**: Multi-format output generators (JSON, Markdown, PlantUML)
- **`tui/`**: Terminal user interface components

### Web Architecture (`sql-mapper/web/`)
**Backend** (`backend/src/`):
- **Axum** web framework with REST API
- **`handlers/`**: HTTP request handlers for connections, mappings, outputs
- **`api/`**: API route definitions
- **`models.rs`**: Web-specific data structures
- **`state.rs`**: Application state management

**Frontend** (`frontend/src/`):
- **React 18** with TypeScript
- **React Router** for navigation
- **TanStack Query** for server state management
- **Axios** for HTTP client
- **Pages**: ConnectionsPage, MappingsPage, MappingDetailPage
- **Components**: Connection management, table browsing, search

### Database Integration
- **Tiberius**: Native Rust SQL Server driver
- **Connection pooling**: Handled at application level
- **Metadata extraction**: Uses INFORMATION_SCHEMA and system views
- **Schema support**: Multi-schema database mapping

### Output Formats
1. **JSON**: Complete schema structure for programmatic use
2. **Markdown**: Human-readable documentation with tables, relationships, indexes
3. **PlantUML**: Visual database diagrams showing entity relationships

### Configuration
- **`config.toml`**: Database connection settings and output preferences
- **Docker Compose**: Test environment with SQL Server 2022 container
- **Test Data**: Realistic multi-schema sample database (HR, Sales, Inventory)

### Key Dependencies
- **Tokio**: Async runtime
- **Tiberius**: SQL Server driver  
- **Ratatui**: Terminal UI framework
- **Axum**: Web framework
- **Serde**: Serialization
- **PlantUML encoding**: Diagram generation