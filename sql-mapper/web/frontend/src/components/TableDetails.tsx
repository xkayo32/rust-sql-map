import React from 'react';
import { Table } from '../api/client';

interface TableDetailsProps {
  table: Table;
}

const TableDetails: React.FC<TableDetailsProps> = ({ table }) => {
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
              <th>Identity</th>
            </tr>
          </thead>
          <tbody>
            {table.columns.map(col => (
              <tr key={col.name}>
                <td>
                  {col.name}
                  {table.primary_keys.some(pk => pk.columns.includes(col.name)) && (
                    <span style={{ marginLeft: '8px', color: '#b8861b' }}>🔑 PK</span>
                  )}
                  {table.foreign_keys.some(fk => fk.column === col.name) && (
                    <span style={{ marginLeft: '8px', color: '#666' }}>🔗 FK</span>
                  )}
                </td>
                <td>{formatColumnType(col)}</td>
                <td>{col.is_nullable ? 'Yes' : 'No'}</td>
                <td>{col.default_value || '-'}</td>
                <td>{col.is_identity ? 'Yes' : '-'}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {table.primary_keys.length > 0 && (
        <div style={{ marginTop: '20px' }}>
          <h4>Primary Keys</h4>
          {table.primary_keys.map(pk => (
            <div key={pk.name} className="card" style={{ padding: '10px', marginBottom: '10px' }}>
              <strong>{pk.name}</strong>: {pk.columns.join(', ')}
            </div>
          ))}
        </div>
      )}

      {table.foreign_keys.length > 0 && (
        <div style={{ marginTop: '20px' }}>
          <h4>Foreign Keys</h4>
          <table className="table">
            <thead>
              <tr>
                <th>Name</th>
                <th>Column</th>
                <th>References</th>
                <th>On Delete</th>
                <th>On Update</th>
              </tr>
            </thead>
            <tbody>
              {table.foreign_keys.map(fk => (
                <tr key={fk.name}>
                  <td>{fk.name}</td>
                  <td>{fk.column}</td>
                  <td>{fk.referenced_schema}.{fk.referenced_table}.{fk.referenced_column}</td>
                  <td>{fk.delete_action}</td>
                  <td>{fk.update_action}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {table.indexes.length > 0 && (
        <div style={{ marginTop: '20px' }}>
          <h4>Indexes</h4>
          <table className="table">
            <thead>
              <tr>
                <th>Name</th>
                <th>Columns</th>
                <th>Type</th>
              </tr>
            </thead>
            <tbody>
              {table.indexes.map(idx => (
                <tr key={idx.name}>
                  <td>{idx.name}</td>
                  <td>{idx.columns.join(', ')}</td>
                  <td>
                    {idx.is_primary && <span className="badge">PRIMARY</span>}
                    {idx.is_unique && <span className="badge">UNIQUE</span>}
                    {idx.is_clustered && <span className="badge">CLUSTERED</span>}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
};

function formatColumnType(col: any): string {
  let type = col.data_type;
  if (col.max_length) {
    type += `(${col.max_length})`;
  } else if (col.precision && col.scale) {
    type += `(${col.precision},${col.scale})`;
  }
  return type;
}

export default TableDetails;