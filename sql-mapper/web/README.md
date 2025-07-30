# SQL Mapper Web Interface

Interface web moderna para o SQL Mapper, permitindo visualização e navegação interativa dos esquemas de banco de dados.

## Arquitetura

```
web/
├── backend/         # API REST em Rust (Axum)
│   ├── src/
│   │   ├── handlers/    # Endpoints da API
│   │   ├── models.rs    # Modelos de dados
│   │   ├── state.rs     # Estado da aplicação
│   │   └── main.rs      # Entrada principal
│   └── Cargo.toml
│
├── frontend/        # Interface React + TypeScript
│   ├── src/
│   │   ├── api/         # Cliente API
│   │   ├── components/  # Componentes React
│   │   ├── pages/       # Páginas da aplicação
│   │   └── App.tsx      # Componente principal
│   └── package.json
│
└── Makefile        # Comandos de build/run
```

## Instalação

### Pré-requisitos
- Rust 1.70+
- Node.js 18+
- npm ou yarn

### Setup
```bash
cd sql-mapper/web
make install
```

## Executando

### Opção 1: Make (Recomendado)
```bash
# Executa backend e frontend simultaneamente
make run-web
```

### Opção 2: Manual
```bash
# Terminal 1 - Backend (porta 3001)
cd backend
cargo run

# Terminal 2 - Frontend (porta 3000)
cd frontend
npm start
```

### Opção 3: Docker
```bash
docker-compose up
```

## Uso

1. Acesse http://localhost:3000
2. Crie uma conexão SQL Server
3. Teste a conexão
4. Crie um mapeamento do banco
5. Explore a estrutura interativamente
6. Exporte em JSON, Markdown ou PlantUML

## Funcionalidades

### Gestão de Conexões
- ✅ Criar/deletar conexões
- ✅ Testar conectividade
- ✅ Armazenar múltiplas conexões

### Mapeamento de Banco
- ✅ Mapear estrutura completa
- ✅ Visualizar schemas e tabelas
- ✅ Detalhes de colunas, PKs, FKs, índices
- ✅ Busca por tabela ou coluna

### Exportação
- ✅ JSON com estrutura completa
- ✅ Markdown documentado
- ✅ PlantUML para diagramas

### Interface
- ✅ Design responsivo
- ✅ Navegação intuitiva
- ✅ Feedback visual de operações
- ✅ Download direto dos arquivos

## API Endpoints

```
GET  /api/health              # Health check
GET  /api/connections         # Listar conexões
POST /api/connections         # Criar conexão
DELETE /api/connections/:id   # Deletar conexão
POST /api/connections/:id/test # Testar conexão

GET  /api/mappings           # Listar mapeamentos
POST /api/mappings           # Criar mapeamento
GET  /api/mappings/:id       # Obter mapeamento

POST /api/outputs/:mapping_id # Gerar outputs
```

## Desenvolvimento

### Backend
```bash
cd backend
cargo watch -x run  # Hot reload
```

### Frontend
```bash
cd frontend
npm start  # Já tem hot reload
```

## Build para Produção

```bash
make build

# Backend compilado em: backend/target/release/sql-mapper-web
# Frontend compilado em: frontend/build/
```

## Próximas Melhorias

- [ ] Persistência em banco de dados
- [ ] Autenticação e multi-usuário
- [ ] Visualização de diagramas inline
- [ ] Comparação entre mapeamentos
- [ ] Histórico de mudanças
- [ ] WebSocket para operações longas