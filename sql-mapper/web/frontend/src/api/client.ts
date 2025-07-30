import axios from 'axios';

const API_BASE_URL = process.env.REACT_APP_API_URL || 'http://localhost:3001/api';

export const apiClient = axios.create({
  baseURL: API_BASE_URL,
  headers: {
    'Content-Type': 'application/json',
  },
});

export interface Connection {
  id: string;
  name: string;
  server: string;
  port: number;
  database: string;
  username: string;
  trust_cert: boolean;
  created_at: string;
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
}

export interface Mapping {
  id: string;
  connection_id: string;
  database_data: Database;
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