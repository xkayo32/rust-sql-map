use anyhow::Result;
use tiberius::{AuthMethod, Client, Config as TiberiusConfig};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};
use futures_util::TryStreamExt;

use crate::config::DatabaseConfig;
use crate::models::*;

pub struct DbMapper {
    client: Client<Compat<TcpStream>>,
    database_name: String,
}

impl DbMapper {
    pub async fn new(config: &DatabaseConfig) -> Result<Self> {
        let mut tiberius_config = TiberiusConfig::new();
        tiberius_config.host(&config.server);
        tiberius_config.port(config.port);
        tiberius_config.database(&config.database);
        tiberius_config.authentication(AuthMethod::sql_server(&config.username, &config.password));
        
        if config.trust_cert {
            tiberius_config.trust_cert();
        }

        let tcp = TcpStream::connect(format!("{}:{}", config.server, config.port)).await?;
        let tcp = tcp.compat_write();
        let client = Client::connect(tiberius_config, tcp).await?;

        Ok(Self {
            client,
            database_name: config.database.clone(),
        })
    }

    pub async fn map_database(&mut self) -> Result<Database> {
        let schemas = self.get_schemas().await?;
        let mut database = Database {
            name: self.database_name.clone(),
            schemas: Vec::new(),
        };

        for schema_name in schemas {
            let tables = self.get_tables(&schema_name).await?;
            let mut schema = Schema {
                name: schema_name.clone(),
                tables: Vec::new(),
            };

            for table_name in tables {
                let table = Table {
                    schema: schema_name.clone(),
                    name: table_name.clone(),
                    columns: self.get_columns(&schema_name, &table_name).await?,
                    primary_keys: self.get_primary_keys(&schema_name, &table_name).await?,
                    foreign_keys: self.get_foreign_keys(&schema_name, &table_name).await?,
                    indexes: self.get_indexes(&schema_name, &table_name).await?,
                };
                schema.tables.push(table);
            }

            database.schemas.push(schema);
        }

        Ok(database)
    }

    async fn get_schemas(&mut self) -> Result<Vec<String>> {
        let query = "SELECT SCHEMA_NAME FROM INFORMATION_SCHEMA.SCHEMATA 
                     WHERE SCHEMA_NAME NOT IN ('sys', 'guest', 'INFORMATION_SCHEMA') 
                     ORDER BY SCHEMA_NAME";
        
        let mut stream = self.client.simple_query(query).await?;
        let mut schemas = Vec::new();

        while let Some(item) = stream.try_next().await? {
            if let tiberius::QueryItem::Row(row) = item {
                if let Some(val) = row.get::<&str, _>(0) {
                    schemas.push(val.to_string());
                }
            }
        }

        Ok(schemas)
    }

    async fn get_tables(&mut self, schema: &str) -> Result<Vec<String>> {
        let query = format!(
            "SELECT TABLE_NAME FROM INFORMATION_SCHEMA.TABLES 
             WHERE TABLE_SCHEMA = '{}' AND TABLE_TYPE = 'BASE TABLE' 
             ORDER BY TABLE_NAME", schema
        );
        
        let mut stream = self.client.simple_query(query).await?;
        let mut tables = Vec::new();

        while let Some(item) = stream.try_next().await? {
            if let tiberius::QueryItem::Row(row) = item {
                if let Some(val) = row.get::<&str, _>(0) {
                    tables.push(val.to_string());
                }
            }
        }

        Ok(tables)
    }

    async fn get_columns(&mut self, schema: &str, table: &str) -> Result<Vec<Column>> {
        let query = format!(
            "SELECT c.COLUMN_NAME, c.DATA_TYPE, c.CHARACTER_MAXIMUM_LENGTH,
                    c.NUMERIC_PRECISION, c.NUMERIC_SCALE, c.IS_NULLABLE,
                    c.COLUMN_DEFAULT,
                    COLUMNPROPERTY(OBJECT_ID('{}.{}'), c.COLUMN_NAME, 'IsIdentity') as IS_IDENTITY
             FROM INFORMATION_SCHEMA.COLUMNS c
             WHERE c.TABLE_SCHEMA = '{}' AND c.TABLE_NAME = '{}'
             ORDER BY c.ORDINAL_POSITION", schema, table, schema, table
        );
        
        let mut stream = self.client.simple_query(query).await?;
        let mut columns = Vec::new();

        while let Some(item) = stream.try_next().await? {
            if let tiberius::QueryItem::Row(row) = item {
                // Temporariamente definindo como None para testar o resto
                let max_length = None; // safe_get_number(2);
                let precision = None; // safe_get_number(3);
                let scale = None; // safe_get_number(4);

                let column = Column {
                    name: row.get::<&str, _>(0).unwrap_or("").to_string(),
                    data_type: row.get::<&str, _>(1).unwrap_or("").to_string(),
                    max_length,
                    precision,
                    scale,
                    is_nullable: row.get::<&str, _>(5).unwrap_or("NO") == "YES",
                    is_identity: row.get::<i32, _>(7).unwrap_or(0) == 1,
                    default_value: row.get::<&str, _>(6).map(|s| s.to_string()),
                };
                columns.push(column);
            }
        }

        Ok(columns)
    }

    async fn get_primary_keys(&mut self, schema: &str, table: &str) -> Result<Vec<PrimaryKey>> {
        let query = format!(
            "SELECT kc.CONSTRAINT_NAME, kc.COLUMN_NAME
             FROM INFORMATION_SCHEMA.KEY_COLUMN_USAGE kc
             JOIN INFORMATION_SCHEMA.TABLE_CONSTRAINTS tc 
                ON kc.CONSTRAINT_NAME = tc.CONSTRAINT_NAME 
                AND kc.TABLE_SCHEMA = tc.TABLE_SCHEMA
             WHERE tc.CONSTRAINT_TYPE = 'PRIMARY KEY' 
                AND kc.TABLE_SCHEMA = '{}' 
                AND kc.TABLE_NAME = '{}'
             ORDER BY kc.CONSTRAINT_NAME, kc.ORDINAL_POSITION", schema, table
        );
        
        let mut stream = self.client.simple_query(query).await?;
        let mut pk_map = std::collections::HashMap::new();

        while let Some(item) = stream.try_next().await? {
            if let tiberius::QueryItem::Row(row) = item {
                let constraint_name = row.get::<&str, _>(0).unwrap_or("").to_string();
                let column_name = row.get::<&str, _>(1).unwrap_or("").to_string();
                
                pk_map.entry(constraint_name).or_insert_with(Vec::new).push(column_name);
            }
        }

        let primary_keys = pk_map.into_iter()
            .map(|(name, columns)| PrimaryKey { name, columns })
            .collect();

        Ok(primary_keys)
    }

    async fn get_foreign_keys(&mut self, schema: &str, table: &str) -> Result<Vec<ForeignKey>> {
        let query = format!(
            "SELECT fk.name AS FK_NAME,
                    COL_NAME(fkc.parent_object_id, fkc.parent_column_id) AS FK_COLUMN,
                    OBJECT_SCHEMA_NAME(fkc.referenced_object_id) AS REF_SCHEMA,
                    OBJECT_NAME(fkc.referenced_object_id) AS REF_TABLE,
                    COL_NAME(fkc.referenced_object_id, fkc.referenced_column_id) AS REF_COLUMN,
                    fk.delete_referential_action_desc AS DELETE_ACTION,
                    fk.update_referential_action_desc AS UPDATE_ACTION
             FROM sys.foreign_keys fk
             JOIN sys.foreign_key_columns fkc ON fk.object_id = fkc.constraint_object_id
             WHERE OBJECT_SCHEMA_NAME(fk.parent_object_id) = '{}'
                AND OBJECT_NAME(fk.parent_object_id) = '{}'", schema, table
        );
        
        let mut stream = self.client.simple_query(query).await?;
        let mut foreign_keys = Vec::new();

        while let Some(item) = stream.try_next().await? {
            if let tiberius::QueryItem::Row(row) = item {
                let fk = ForeignKey {
                    name: row.get::<&str, _>(0).unwrap_or("").to_string(),
                    column: row.get::<&str, _>(1).unwrap_or("").to_string(),
                    referenced_schema: row.get::<&str, _>(2).unwrap_or("").to_string(),
                    referenced_table: row.get::<&str, _>(3).unwrap_or("").to_string(),
                    referenced_column: row.get::<&str, _>(4).unwrap_or("").to_string(),
                    delete_action: row.get::<&str, _>(5).unwrap_or("NO_ACTION").to_string(),
                    update_action: row.get::<&str, _>(6).unwrap_or("NO_ACTION").to_string(),
                };
                foreign_keys.push(fk);
            }
        }

        Ok(foreign_keys)
    }

    async fn get_indexes(&mut self, schema: &str, table: &str) -> Result<Vec<Index>> {
        let query = format!(
            "SELECT i.name AS INDEX_NAME,
                    COL_NAME(ic.object_id, ic.column_id) AS COLUMN_NAME,
                    i.is_unique,
                    i.type_desc,
                    i.is_primary_key
             FROM sys.indexes i
             JOIN sys.index_columns ic ON i.object_id = ic.object_id AND i.index_id = ic.index_id
             WHERE OBJECT_SCHEMA_NAME(i.object_id) = '{}'
                AND OBJECT_NAME(i.object_id) = '{}'
                AND i.type > 0
             ORDER BY i.name, ic.key_ordinal", schema, table
        );
        
        let mut stream = self.client.simple_query(query).await?;
        let mut index_map = std::collections::HashMap::new();

        while let Some(item) = stream.try_next().await? {
            if let tiberius::QueryItem::Row(row) = item {
                let index_name = row.get::<&str, _>(0).unwrap_or("").to_string();
                let column_name = row.get::<&str, _>(1).unwrap_or("").to_string();
                let is_unique = row.get::<bool, _>(2).unwrap_or(false);
                let type_desc = row.get::<&str, _>(3).unwrap_or("");
                let is_primary = row.get::<bool, _>(4).unwrap_or(false);
                
                let entry = index_map.entry(index_name.clone()).or_insert_with(|| {
                    (Vec::new(), is_unique, type_desc.contains("CLUSTERED"), is_primary)
                });
                entry.0.push(column_name);
            }
        }

        let indexes = index_map.into_iter()
            .map(|(name, (columns, is_unique, is_clustered, is_primary))| Index {
                name,
                columns,
                is_unique,
                is_clustered,
                is_primary,
            })
            .collect();

        Ok(indexes)
    }
}