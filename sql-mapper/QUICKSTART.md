# SQL Mapper - Guia Rápido

## Instalação Rápida

### Windows

1. **Instalar dependências**
   ```powershell
   # Instalar Rust (se não tiver)
   winget install Rustlang.Rust.GNU
   
   # Instalar Node.js (se não tiver)
   winget install OpenJS.NodeJS
   ```

2. **Clonar e configurar**
   ```powershell
   cd sql-mapper
   # Instalar dependências
   cargo fetch
   cd web\frontend
   npm install
   cd ..\..
   ```

3. **Executar**
   ```powershell
   # Terminal 1 - Backend
   cd web\backend
   cargo run
   
   # Terminal 2 - Frontend
   cd web\frontend
   npm start
   ```

### Linux/macOS

1. **Usando Make**
   ```bash
   make install  # Instala dependências
   make run-web  # Executa backend e frontend
   ```

2. **Manual**
   ```bash
   # Backend
   cd web/backend && cargo run
   
   # Frontend (novo terminal)
   cd web/frontend && npm start
   ```

## Uso Básico

1. **Acesse** http://localhost:3000

2. **Crie uma conexão**
   - Clique em "New Connection"
   - Preencha os dados do SQL Server
   - Teste a conexão

3. **Mapeie o banco**
   - Vá para "Mappings"
   - Selecione a conexão
   - Clique em "Map Database"

4. **Explore**
   - Navegue pelas tabelas
   - Use a busca para filtrar
   - Visualize detalhes de colunas, chaves e índices

## Problemas Comuns

### Erro de CORS
- Certifique-se que o backend está rodando em http://localhost:8080
- O frontend deve estar em http://localhost:3000

### Conexão recusada
- Verifique se o SQL Server está acessível
- Confirme usuário e senha
- Para SQL Server local, use "localhost" ou "."

### Build falha
```bash
# Limpar e reconstruir
make clean
make install
make build
```