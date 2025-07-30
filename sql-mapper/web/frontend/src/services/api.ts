import axios from 'axios';

const api = axios.create({
  baseURL: '/api',
});

export interface Connection {
  id: string;
  name: string;
  server: string;
  port: number;
  database: string;
  username: string;
  created_at: string;
  updated_at: string;
}

export interface CreateConnectionRequest {
  name: string;
  server: string;
  port: number;
  database: string;
  username: string;
  password: string;
  trust_cert: boolean;
}

export interface TestConnectionResponse {
  success: boolean;
  message: string;
  server_version?: string;
}

export interface Mapping {
  id: string;
  connection_id: string;
  database_name: string;
  schemas_count: number;
  tables_count: number;
  created_at: string;
}

export interface Database {
  name: string;
  schemas: Schema[];
}

export interface Schema {
  name: string;
  tables: Table[];
}

export interface Table {
  schema: string;
  name: string;
  columns: Column[];
  primary_keys: PrimaryKey[];
  foreign_keys: ForeignKey[];
  indexes: Index[];
}

export interface Column {
  name: string;
  data_type: string;
  max_length?: number;
  precision?: number;
  scale?: number;
  is_nullable: boolean;
  is_identity: boolean;
  default_value?: string;
}

export interface PrimaryKey {
  name: string;
  columns: string[];
}

export interface ForeignKey {
  name: string;
  column: string;
  referenced_schema: string;
  referenced_table: string;
  referenced_column: string;
  delete_action: string;
  update_action: string;
}

export interface Index {
  name: string;
  columns: string[];
  is_unique: boolean;
  is_clustered: boolean;
  is_primary: boolean;
}

export interface TableInfo {
  schema: string;
  name: string;
  columns_count: number;
  has_primary_key: boolean;
  foreign_keys_count: number;
}

// Connection APIs
export const connectionApi = {
  list: () => api.get<Connection[]>('/connections'),
  get: (id: string) => api.get<Connection>(`/connections/${id}`),
  create: (data: CreateConnectionRequest) => api.post<Connection>('/connections', data),
  delete: (id: string) => api.delete(`/connections/${id}`),
  test: (id: string) => api.post<TestConnectionResponse>(`/connections/${id}/test`),
};

// Mapping APIs
export const mappingApi = {
  create: (connectionId: string) => api.post<Mapping>('/mappings', { connection_id: connectionId }),
  get: (id: string) => api.get<Database>(`/mappings/${id}`),
  getTables: (id: string) => api.get<TableInfo[]>(`/mappings/${id}/tables`),
  searchTables: (id: string, query: string, searchType: 'table_name' | 'column_name' | 'all') => 
    api.post<TableInfo[]>(`/mappings/${id}/search`, { query, search_type: searchType }),
};

// Output APIs
export const outputApi = {
  generate: (mappingId: string, formats: string[]) => 
    api.post('/outputs/generate', { mapping_id: mappingId, formats }),
  previewPlantUML: (mappingId: string) => 
    api.post<string>(`/outputs/preview/${mappingId}/plantuml`, null, { responseType: 'text' }),
};

export default api;