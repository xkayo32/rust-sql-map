# SQL Mapper - Terminal Interface

Interface de terminal interativa para o SQL Server Database Mapper, criada com Ratatui para uma experiência de usuário melhorada no terminal.

## Características

### Interface Moderna em Terminal
- **Menu Principal**: Navegação intuitiva com setas e Enter
- **Formulário de Conexão**: Campos interativos com navegação via Tab
- **Visualização de Dados**: Browse interativo de schemas, tabelas e colunas
- **Sistema de Mensagens**: Popups informativos para feedback do usuário
- **Exportação Integrada**: Geração de arquivos JSON, Markdown e PlantUML

### Funcionalidades

#### 🔌 Conexão com SQL Server
- Formulário interativo para configurar conexão
- Campos: Servidor, Database, Usuário, Senha, Porta
- Validação e feedback de conexão em tempo real
- Configurações padrão para ambiente de teste

#### 📊 Navegação de Database
- **Listagem de Schemas**: Mostra apenas schemas com tabelas
- **Exploração de Tabelas**: Lista tabelas com contagem de colunas
- **Detalhes Completos**: Visualização de colunas, tipos, PKs, FKs e índices
- **Navegação Hierárquica**: Database → Schema → Tabela → Detalhes

#### 📤 Sistema de Exportação
- **JSON**: Estrutura completa do banco em formato JSON
- **Markdown**: Documentação formatada para leitura
- **PlantUML**: Diagramas de relacionamento
- **Exportação em Lote**: Todos os formatos de uma vez
- **Feedback Visual**: Status de sucesso/erro para cada formato

## Instalação e Uso

### Compilação
```bash
cd sql-mapper
cargo build --bin sql-mapper-tui --release
```

### Execução
```bash
# Modo debug
cargo run --bin sql-mapper-tui

# Binário compilado
./target/release/sql-mapper-tui.exe
```

### Ambiente de Teste
Para testar com o banco de dados de exemplo:

1. **Inicie o SQL Server**:
   ```bash
   docker-compose up -d
   ```

2. **Execute a interface terminal**:
   ```bash
   cargo run --bin sql-mapper-tui
   ```

3. **Configure a conexão** (valores padrão):
   - Servidor: `localhost`
   - Database: `TestDB`
   - Usuário: `sa`
   - Senha: `SqlServer2022!`
   - Porta: `1433`

## Navegação e Controles

### Menu Principal
- **↑/↓**: Navegar entre opções
- **Enter**: Selecionar opção
- **Esc**: Sair da aplicação

### Formulário de Conexão
- **Tab/Shift+Tab**: Navegar entre campos
- **Backspace**: Apagar caracteres
- **Enter**: Tentar conexão
- **Esc**: Voltar ao menu principal

### Visualização de Dados
- **↑/↓**: Navegar listas
- **Enter**: Entrar no item selecionado
- **Esc**: Voltar ao nível anterior

### Visualização de Tabelas
- **↑/↓** ou **j/k**: Scroll do conteúdo
- **Page Up/Page Down**: Scroll rápido
- **Esc**: Voltar à lista de tabelas

### Menu de Exportação
- **↑/↓**: Selecionar formato
- **Enter**: Executar exportação
- **Esc**: Cancelar

## Arquitetura

### Estados da Aplicação
```rust
enum AppState {
    MainMenu,           // Menu principal
    ConnectionForm,     // Formulário de conexão
    DatabaseView,       // Lista de schemas
    SchemaView(Schema), // Lista de tabelas do schema
    TableView(Table),   // Detalhes da tabela
    ExportMenu,         // Opções de exportação
    ExportResults(Vec<String>), // Resultados da exportação
}
```

### Componentes Principais
- **TuiApp**: Estrutura principal da aplicação
- **ConnectionForm**: Gerenciamento do formulário de conexão
- **Navegação**: Sistema de estados para navegação hierárquica
- **Renderização**: Interface responsiva com ratatui

## Vantagens da Interface Terminal

### Performance
- **Baixo Uso de Recursos**: Interface leve sem overhead gráfico
- **Startup Rápido**: Inicialização instantânea
- **Responsividade**: Navegação fluida mesmo com grandes datasets

### Usabilidade
- **Navegação Intuitiva**: Controles familiares (setas, Enter, Esc)
- **Feedback Imediato**: Mensagens claras de status
- **Workflow Eficiente**: Acesso rápido a todas as funcionalidades

### Compatibilidade
- **Cross-Platform**: Funciona em Windows, Linux e macOS
- **SSH Friendly**: Pode ser usado via conexão SSH
- **Terminal Padrão**: Não requer instalação de dependências gráficas

## Comparação com Interfaces

| Aspecto | Terminal (TUI) | Web Interface | CLI Simples |
|---------|----------------|---------------|-------------|
| Interatividade | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ⭐⭐ |
| Performance | ⭐⭐⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐⭐⭐ |
| Usabilidade | ⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ⭐⭐ |
| Setup | ⭐⭐⭐⭐⭐ | ⭐⭐⭐ | ⭐⭐⭐⭐⭐ |
| Recursos | ⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ | ⭐⭐⭐ |

## Próximas Melhorias

- [ ] **Search/Filter**: Busca em tempo real por tabelas e colunas
- [ ] **Temas**: Suporte a diferentes esquemas de cores
- [ ] **Histórico**: Lista de conexões recentes
- [ ] **Export Config**: Configuração de opções de exportação
- [ ] **Keyboard Shortcuts**: Atalhos avançados para power users
- [ ] **Resize Support**: Melhor adaptação a mudanças de tamanho do terminal

## Logs e Debug

Para debug, compile em modo desenvolvimento:
```bash
cargo run --bin sql-mapper-tui
```

Para logs detalhados:
```bash
RUST_LOG=debug cargo run --bin sql-mapper-tui
```

## Dependências

- **ratatui**: Framework para interfaces de terminal
- **crossterm**: Manipulação de terminal cross-platform
- **tokio**: Runtime assíncrono para conexões de banco
- **tiberius**: Driver SQL Server para Rust
- **serde**: Serialização para JSON
- **anyhow**: Tratamento de erros

Esta interface terminal oferece a melhor combinação de funcionalidade, performance e usabilidade para mapeamento de bancos SQL Server em ambiente de terminal.