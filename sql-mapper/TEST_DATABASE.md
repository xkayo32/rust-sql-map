# Ambiente de Teste SQL Server

Este diretório contém um ambiente completo de teste com SQL Server em Docker, incluindo um banco de dados de exemplo com múltiplos schemas, tabelas e relacionamentos.

## 🚀 Quick Start

### Windows
```bash
# Iniciar ambiente
init-test-db.bat

# Parar ambiente
init-test-db.bat stop

# Limpar tudo (incluindo volumes)
init-test-db.bat clean
```

### Linux/Mac
```bash
# Dar permissão de execução
chmod +x init-test-db.sh

# Iniciar ambiente
./init-test-db.sh

# Parar ambiente
./init-test-db.sh stop

# Limpar tudo
./init-test-db.sh clean
```

## 📊 Estrutura do Banco de Teste

O banco `TestDB` contém 3 schemas com dados realistas:

### Schema: HR (Recursos Humanos)
- **Departments**: 8 departamentos com orçamentos
- **Employees**: 15 funcionários com hierarquia
- **JobHistory**: Histórico de cargos

### Schema: Sales (Vendas)  
- **Customers**: 10 clientes com limites de crédito
- **Orders**: 50 pedidos com status variados
- **OrderDetails**: Detalhes dos pedidos

### Schema: Inventory (Inventário)
- **Categories**: 8 categorias de produtos
- **Products**: 25 produtos diversos
- **Suppliers**: 8 fornecedores

## 🔗 Relacionamentos

- Employees → Departments (N:1)
- Employees → Employees (auto-referência para hierarquia)
- Orders → Customers (N:1)
- Orders → Employees (N:1)
- OrderDetails → Orders (N:1)
- OrderDetails → Products (N:1)
- Products → Categories (N:1)
- Products → Suppliers (N:1)

## 🔧 Configuração do SQL Mapper

### 1. Arquivo config.toml
```toml
[database]
server = "localhost"
port = 1433
database = "TestDB"
username = "sa"
password = "SqlServer2022!"
trust_cert = true

[output]
dir = "output"
formats = ["json", "markdown", "plantuml"]
```

### 2. Interface Web
```bash
# Terminal 1 - Backend
cd web/backend
cargo run

# Terminal 2 - Frontend
cd web/frontend
npm start
```

Acesse: http://localhost:3000

## 📝 Testar Conexão Manual

```bash
# Via Docker
docker exec -it sqlserver-test /opt/mssql-tools/bin/sqlcmd \
  -S localhost -U sa -P "SqlServer2022!" \
  -Q "SELECT COUNT(*) as Tables FROM TestDB.INFORMATION_SCHEMA.TABLES WHERE TABLE_TYPE = 'BASE TABLE'"

# Via sqlcmd local (se instalado)
sqlcmd -S localhost,1433 -U sa -P "SqlServer2022!" -d TestDB -Q "SELECT @@VERSION"
```

## 🎯 Casos de Uso para Teste

1. **Mapeamento Completo**: Execute o SQL Mapper para mapear todas as 11 tabelas
2. **Relacionamentos**: Verifique se todas as FKs são detectadas corretamente
3. **Índices**: Confirme detecção de índices únicos, compostos e filtrados
4. **Tipos de Dados**: Teste variados tipos (VARCHAR, DECIMAL, BIT, DATETIME2, etc.)
5. **Constraints**: Valide detecção de CHECK constraints

## 🐛 Troubleshooting

### Container não inicia
```bash
# Verificar logs
docker logs sqlserver-test

# Verificar se porta 1433 está livre
netstat -an | findstr :1433
```

### Erro de conexão
- Verifique se o firewall permite porta 1433
- Confirme que Docker Desktop está rodando
- Aguarde 30-60 segundos após iniciar o container

### Scripts SQL falham
```bash
# Executar scripts manualmente
docker cp test-data/01-create-database.sql sqlserver-test:/tmp/
docker exec -it sqlserver-test /opt/mssql-tools/bin/sqlcmd \
  -S localhost -U sa -P "SqlServer2022!" -i /tmp/01-create-database.sql
```

## 📊 Estatísticas do Banco

- **Schemas**: 3 (HR, Sales, Inventory)
- **Tabelas**: 11
- **Colunas**: ~100
- **Foreign Keys**: 11
- **Índices**: 15+
- **Registros**: ~400

## 🔒 Segurança

⚠️ **ATENÇÃO**: Este ambiente usa senha padrão e é apenas para TESTES LOCAIS. Nunca use estas credenciais em produção!