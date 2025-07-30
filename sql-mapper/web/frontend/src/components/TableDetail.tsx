import React from 'react';
import { Table } from '../services/api';

interface TableDetailProps {
  table: Table;
}

const TableDetail: React.FC<TableDetailProps> = ({ table }) => {
  const getDataTypeDisplay = (col: any) => {
    let type = col.data_type;
    if (col.max_length) {
      type += `(${col.max_length})`;
    } else if (col.precision && col.scale) {
      type += `(${col.precision}, ${col.scale})`;
    }
    return type;
  };

  return (
    <div>
      <h3>{table.schema}.{table.name}</h3>
      
      <div style={{ marginTop: '20px' }}>
        <h4>Columns ({table.columns.length})</h4>
        <table className="table">
          <thead>
            <tr>
              <th>Name</th>
              <th>Type</th>
              <th>Nullable</th>
              <th>Default</th>
              <th>Attributes</th>
            </tr>
          </thead>
          <tbody>
            {table.columns.map((col, index) => (
              <tr key={index}>
                <td>{col.name}</td>
                <td>{getDataTypeDisplay(col)}</td>
                <td>{col.is_nullable ? 'Yes' : 'No'}</td>
                <td>{col.default_value || '-'}</td>
                <td>
                  {col.is_identity && <span style={{ 
                    background: '#007bff', 
                    color: 'white', 
                    padding: '2px 6px', 
                    borderRadius: '3px',
                    fontSize: '12px'
                  }}>Identity</span>}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {table.primary_keys.length > 0 && (
        <div style={{ marginTop: '20px' }}>
          <h4>Primary Keys</h4>
          {table.primary_keys.map((pk, index) => (
            <div key={index} style={{ padding: '10px', background: '#f5f5f5', marginBottom: '5px' }}>
              <strong>{pk.name}</strong>: {pk.columns.join(', ')}
            </div>
          ))}
        </div>
      )}

      {table.foreign_keys.length > 0 && (
        <div style={{ marginTop: '20px' }}>
          <h4>Foreign Keys</h4>
          {table.foreign_keys.map((fk, index) => (
            <div key={index} style={{ padding: '10px', background: '#f5f5f5', marginBottom: '5px' }}>
              <strong>{fk.name}</strong><br />
              {fk.column} → {fk.referenced_schema}.{fk.referenced_table}.{fk.referenced_column}<br />
              <small>ON DELETE {fk.delete_action} | ON UPDATE {fk.update_action}</small>
            </div>
          ))}
        </div>
      )}

      {table.indexes.length > 0 && (
        <div style={{ marginTop: '20px' }}>
          <h4>Indexes</h4>
          {table.indexes.map((idx, index) => (
            <div key={index} style={{ padding: '10px', background: '#f5f5f5', marginBottom: '5px' }}>
              <strong>{idx.name}</strong><br />
              Columns: {idx.columns.join(', ')}<br />
              <div style={{ marginTop: '5px' }}>
                {idx.is_unique && <span style={{ marginRight: '10px' }}>✓ Unique</span>}
                {idx.is_clustered && <span style={{ marginRight: '10px' }}>✓ Clustered</span>}
                {idx.is_primary && <span>✓ Primary</span>}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};

export default TableDetail;