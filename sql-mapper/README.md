# SQL Server Database Mapper

Um mapeador simples e eficiente para documentar a estrutura de bancos de dados SQL Server.

## Funcionalidades

- 🔍 Extração completa de metadados do banco
- 📊 Geração de diagramas UML (PlantUML)
- 📝 Documentação em Markdown
- 🗂️ Export em JSON
- ⚡ Configuração simples via TOML

## Instalação

```bash
# Clone o repositório
git clone <seu-repo>
cd sql-mapper

# Build do projeto
cargo build --release
```

## Configuração

Edite o arquivo `config.toml`:

```toml
[database]
server = "localhost"        # Servidor SQL
port = 1433                 # Porta (padrão: 1433)
database = "seu_banco"      # Nome do banco
username = "sa"             # Usuário
password = "sua_senha"      # Senha
trust_cert = true           # Confiar no certificado SSL

[output]
dir = "output"                              # Diretório de saída
formats = ["json", "markdown", "plantuml"]  # Formatos desejados
```

## Uso

```bash
# Executar o mapeador
cargo run

# Ou usando o binário compilado
./target/release/sql-mapper
```

## Saídas Geradas

### 1. JSON (`database_schema.json`)
Estrutura completa do banco em formato JSON, ideal para integração com outras ferramentas.

### 2. Markdown (`database_documentation.md`)
Documentação legível com:
- Tabelas organizadas por schema
- Detalhes de colunas (tipo, nullable, default, identity)
- Chaves primárias
- Chaves estrangeiras com ações referenciais
- Índices (únicos, clusterizados, primários)

### 3. PlantUML (`database_diagram.puml`)
Diagrama visual do banco mostrando:
- Todas as tabelas e colunas
- Relacionamentos entre tabelas
- Identificação visual de PKs e FKs

Para visualizar o diagrama:
- Use o [PlantUML Online](http://www.plantuml.com/plantuml)
- Ou instale o PlantUML localmente

## Exemplo de Saída

```
SQL Server Database Mapper v0.1.0
=================================

✓ Configuração carregada
  Servidor: localhost:1433
  Database: AdventureWorks

Conectando ao SQL Server...
✓ Conexão estabelecida

Mapeando estrutura do banco...

✓ Mapeamento concluído!
  Schemas: 5
  Tabelas: 71

Gerando outputs...
✓ JSON gerado: database_schema.json
✓ Markdown gerado: database_documentation.md
✓ PlantUML gerado: database_diagram.puml

✓ Processo concluído com sucesso!
  Arquivos salvos em: output/
```

## Requisitos

- Rust 1.70+
- SQL Server 2012+ (ou Azure SQL)
- Acesso de leitura ao banco de dados