import React from 'react';
import { Connection, TestConnectionResponse } from '../services/api';

interface ConnectionListProps {
  connections: Connection[];
  onDelete: (id: string) => void;
  onTest: (id: string) => void;
  testResults?: TestConnectionResponse;
}

const ConnectionList: React.FC<ConnectionListProps> = ({ 
  connections, 
  onDelete, 
  onTest,
  testResults 
}) => {
  if (connections.length === 0) {
    return (
      <div style={{ textAlign: 'center', padding: '40px', color: '#666' }}>
        No connections configured. Create one to get started.
      </div>
    );
  }

  return (
    <div>
      <h3>Configured Connections</h3>
      <table className="table">
        <thead>
          <tr>
            <th>Name</th>
            <th>Server</th>
            <th>Database</th>
            <th>Username</th>
            <th>Created</th>
            <th>Actions</th>
          </tr>
        </thead>
        <tbody>
          {connections.map(conn => (
            <tr key={conn.id}>
              <td>{conn.name}</td>
              <td>{conn.server}:{conn.port}</td>
              <td>{conn.database}</td>
              <td>{conn.username}</td>
              <td>{new Date(conn.created_at).toLocaleDateString()}</td>
              <td style={{ display: 'flex', gap: '10px' }}>
                <button
                  className="button button-secondary"
                  onClick={() => onTest(conn.id)}
                  style={{ fontSize: '14px', padding: '5px 10px' }}
                >
                  Test
                </button>
                <button
                  className="button button-danger"
                  onClick={() => onDelete(conn.id)}
                  style={{ fontSize: '14px', padding: '5px 10px' }}
                >
                  Delete
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};

export default ConnectionList;