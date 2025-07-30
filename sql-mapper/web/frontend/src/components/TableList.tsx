import React from 'react';
import { TableInfo } from '../services/api';

interface TableListProps {
  tables: TableInfo[];
  onSelect: (schema: string, table: string) => void;
}

const TableList: React.FC<TableListProps> = ({ tables, onSelect }) => {
  return (
    <div style={{ maxHeight: '600px', overflowY: 'auto' }}>
      {tables.map((table, index) => (
        <div
          key={index}
          onClick={() => onSelect(table.schema, table.name)}
          style={{
            padding: '10px',
            cursor: 'pointer',
            borderBottom: '1px solid #eee',
            transition: 'background-color 0.2s'
          }}
          onMouseEnter={(e) => e.currentTarget.style.backgroundColor = '#f5f5f5'}
          onMouseLeave={(e) => e.currentTarget.style.backgroundColor = 'transparent'}
        >
          <div style={{ fontWeight: 500 }}>
            {table.schema}.{table.name}
          </div>
          <div style={{ fontSize: '14px', color: '#666', marginTop: '5px' }}>
            {table.columns_count} columns
            {table.has_primary_key && ' • PK'}
            {table.foreign_keys_count > 0 && ` • ${table.foreign_keys_count} FK`}
          </div>
        </div>
      ))}
    </div>
  );
};

export default TableList;