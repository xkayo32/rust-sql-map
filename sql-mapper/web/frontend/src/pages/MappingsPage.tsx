import React from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { useNavigate } from 'react-router-dom';
import { mappingsApi } from '../api/mappings';
import { connectionsApi } from '../api/connections';

const MappingsPage: React.FC = () => {
  const navigate = useNavigate();
  const queryClient = useQueryClient();

  const { data: mappings, isLoading: mappingsLoading } = useQuery({
    queryKey: ['mappings'],
    queryFn: mappingsApi.list,
  });

  const { data: connections } = useQuery({
    queryKey: ['connections'],
    queryFn: connectionsApi.list,
  });

  const createMappingMutation = useMutation({
    mutationFn: mappingsApi.create,
    onSuccess: (data) => {
      queryClient.invalidateQueries({ queryKey: ['mappings'] });
      navigate(`/mappings/${data.id}`);
    },
  });

  const handleCreateMapping = (connectionId: string) => {
    if (window.confirm('This will map the entire database structure. Continue?')) {
      createMappingMutation.mutate(connectionId);
    }
  };

  if (mappingsLoading) {
    return <div className="container"><div className="loading">Loading...</div></div>;
  }

  return (
    <div className="container">
      <h1>Database Mappings</h1>

      {connections && connections.length > 0 && (
        <div className="card">
          <h2>Create New Mapping</h2>
          <p>Select a connection to map its database structure:</p>
          <div style={{ display: 'flex', gap: '10px', flexWrap: 'wrap' }}>
            {connections.map(conn => (
              <button
                key={conn.id}
                className="btn"
                onClick={() => handleCreateMapping(conn.id)}
                disabled={createMappingMutation.isPending}
              >
                Map {conn.name}
              </button>
            ))}
          </div>
          {createMappingMutation.isPending && (
            <div className="alert alert-info" style={{ marginTop: '20px' }}>
              Mapping database structure... This may take a few moments.
            </div>
          )}
        </div>
      )}

      <div className="card">
        <h2>Existing Mappings</h2>
        {mappings && mappings.length > 0 ? (
          <table className="table">
            <thead>
              <tr>
                <th>Database</th>
                <th>Schemas</th>
                <th>Tables</th>
                <th>Created</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {mappings.map(mapping => {
                const totalTables = mapping.database_data.schemas.reduce(
                  (sum, schema) => sum + schema.tables.length,
                  0
                );
                return (
                  <tr key={mapping.id}>
                    <td>{mapping.database_data.name}</td>
                    <td>{mapping.database_data.schemas.length}</td>
                    <td>{totalTables}</td>
                    <td>{new Date(mapping.created_at).toLocaleString()}</td>
                    <td>
                      <button
                        className="btn"
                        onClick={() => navigate(`/mappings/${mapping.id}`)}
                      >
                        View Details
                      </button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        ) : (
          <p>No mappings yet. Create your first mapping above.</p>
        )}
      </div>
    </div>
  );
};

export default MappingsPage;