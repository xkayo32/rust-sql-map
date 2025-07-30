# 📁 Localização dos Arquivos Gerados

## 🎯 **Resposta à sua pergunta: "para onde vai o arquivo gerado?"**

Os arquivos são salvos na pasta **`output/`** dentro do diretório do projeto.

## 📂 **Estrutura de Diretórios:**

```
F:\teste-edie\
├── src/
├── output/                    ← Pasta criada automaticamente
│   ├── schema_TestDB_20250130_143022.json
│   ├── schema_TestDB_20250130_143045.md
│   └── schema_TestDB_20250130_143102.puml
├── Cargo.toml
└── credenciais_teste.txt
```

## 📄 **Formatos e Nomes dos Arquivos:**

### 🔧 **Padrão de Nomenclatura:**
`schema_{BANCO}_{TIMESTAMP}.{EXTENSÃO}`

### 📋 **Exemplos Reais:**

| Formato | Nome do Arquivo | Exemplo |
|---------|----------------|---------|
| **JSON** | `schema_TestDB_20250130_143022.json` | `output/schema_TestDB_20250130_143022.json` |
| **Markdown** | `schema_TestDB_20250130_143045.md` | `output/schema_TestDB_20250130_143045.md` |
| **PlantUML** | `schema_TestDB_20250130_143102.puml` | `output/schema_TestDB_20250130_143102.puml` |

### ⏰ **Formato do Timestamp:**
- **Formato:** `YYYYMMDD_HHMMSS`
- **Exemplo:** `20250130_143022` = 30 de Janeiro de 2025, 14:30:22

## 📊 **Conteúdo dos Arquivos:**

### 🔗 **JSON (Para APIs/Integração):**
```json
{
  "database": "TestDB",
  "server": "localhost",
  "generated_at": "2025-01-30T14:30:22Z",
  "total_tables": 3,
  "tables": {
    "HR.Employees": {
      "name": "Employees",
      "schema": "HR",
      "row_count": 15,
      "columns": [...],
      "indexes": [...],
      "foreign_keys": [...]
    }
  }
}
```

### 📝 **Markdown (Para Documentação):**
```markdown
# Database Schema: TestDB

**Server:** localhost
**Generated:** 2025-01-30 14:30:22 UTC
**Total Tables:** 3

## Schema: HR

### HR.Employees
**Row Count:** 15

| Column | Type | Nullable | Key |
|--------|------|----------|-----|
| id | int | No | PK |
| name | nvarchar(100) | No | - |
| created_at | datetime2 | Yes | - |
```

### 🗺️ **PlantUML (Para Diagramas):**
```plantuml
@startuml
title Database Schema: TestDB

entity "HR.Employees" {
  * id : int <<PK>>
  --
  name : nvarchar(100)
  created_at : datetime2
}

entity "Sales.Orders" {
  * id : int <<PK>>
  --
  customer_id : int
  order_date : datetime2
}

HR.Employees ||--o{ Sales.Orders : contains
@enduml
```

## 🔍 **Como Encontrar os Arquivos:**

### 💻 **No Windows Explorer:**
1. Navegue até `F:\teste-edie\`
2. Procure pela pasta `output`
3. Os arquivos estarão listados por data/hora

### ⌨️ **Na Linha de Comando:**
```cmd
cd F:\teste-edie\output
dir
```

### 🔎 **No TUI (Interface do Sistema):**
- O nome completo do arquivo é mostrado na tela "Processing"
- Aparece como: **💾 Output File:** `output/schema_TestDB_20250130_143022.json`
- Fica **verde e negrito** quando o arquivo é criado com sucesso

## 🚀 **Recursos Automáticos:**

✅ **Pasta criada automaticamente** - Não precisa criar manualmente
✅ **Nomes únicos** - Timestamp evita sobrescrever arquivos
✅ **Múltiplos formatos** - JSON, Markdown, PlantUML conforme escolha
✅ **Feedback visual** - TUI mostra onde o arquivo foi salvo
✅ **Organização por banco** - Nome do banco no nome do arquivo

## 🛠️ **Para Usar os Arquivos:**

- **JSON:** Importar em aplicações, APIs, ferramentas de desenvolvimento
- **Markdown:** Documentação em GitHub, wikis, sites estáticos
- **PlantUML:** Gerar diagramas em editores que suportam PlantUML

---
**Gerado pelo SQL Server Database Mapper TUI**  
**Localização:** `F:\teste-edie\output/`