import React, { useState } from 'react';
import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { connectionsApi } from '../api/connections';
import { CreateConnectionRequest } from '../api/client';

const ConnectionsPage: React.FC = () => {
  const queryClient = useQueryClient();
  const [showForm, setShowForm] = useState(false);
  const [formData, setFormData] = useState<CreateConnectionRequest>({
    name: '',
    server: 'localhost',
    port: 1433,
    database: '',
    username: 'sa',
    password: '',
    trust_cert: true,
  });

  const { data: connections, isLoading } = useQuery({
    queryKey: ['connections'],
    queryFn: connectionsApi.list,
  });

  const createMutation = useMutation({
    mutationFn: connectionsApi.create,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['connections'] });
      setShowForm(false);
      setFormData({
        name: '',
        server: 'localhost',
        port: 1433,
        database: '',
        username: 'sa',
        password: '',
        trust_cert: true,
      });
    },
  });

  const deleteMutation = useMutation({
    mutationFn: connectionsApi.delete,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['connections'] });
    },
  });

  const testMutation = useMutation({
    mutationFn: connectionsApi.test,
  });

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    createMutation.mutate(formData);
  };

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const { name, value, type, checked } = e.target;
    setFormData(prev => ({
      ...prev,
      [name]: type === 'checkbox' ? checked : name === 'port' ? parseInt(value) : value,
    }));
  };

  if (isLoading) {
    return <div className="container"><div className="loading">Loading...</div></div>;
  }

  return (
    <div className="container">
      <h1>Connections</h1>
      
      <div className="card">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '20px' }}>
          <h2>Manage Connections</h2>
          <button className="btn" onClick={() => setShowForm(!showForm)}>
            {showForm ? 'Cancel' : 'New Connection'}
          </button>
        </div>

        {showForm && (
          <form onSubmit={handleSubmit} className="card">
            <div className="form-group">
              <label>Connection Name</label>
              <input
                type="text"
                name="name"
                className="form-control"
                value={formData.name}
                onChange={handleChange}
                required
              />
            </div>

            <div className="form-group">
              <label>Server</label>
              <input
                type="text"
                name="server"
                className="form-control"
                value={formData.server}
                onChange={handleChange}
                required
              />
            </div>

            <div className="form-group">
              <label>Port</label>
              <input
                type="number"
                name="port"
                className="form-control"
                value={formData.port}
                onChange={handleChange}
                required
              />
            </div>

            <div className="form-group">
              <label>Database</label>
              <input
                type="text"
                name="database"
                className="form-control"
                value={formData.database}
                onChange={handleChange}
                required
              />
            </div>

            <div className="form-group">
              <label>Username</label>
              <input
                type="text"
                name="username"
                className="form-control"
                value={formData.username}
                onChange={handleChange}
                required
              />
            </div>

            <div className="form-group">
              <label>Password</label>
              <input
                type="password"
                name="password"
                className="form-control"
                value={formData.password}
                onChange={handleChange}
                required
              />
            </div>

            <div className="form-group">
              <label style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
                <input
                  type="checkbox"
                  name="trust_cert"
                  checked={formData.trust_cert}
                  onChange={handleChange}
                />
                Trust Server Certificate
              </label>
            </div>

            <button type="submit" className="btn" disabled={createMutation.isPending}>
              {createMutation.isPending ? 'Creating...' : 'Create Connection'}
            </button>
          </form>
        )}

        {connections && connections.length > 0 ? (
          <table className="table">
            <thead>
              <tr>
                <th>Name</th>
                <th>Server</th>
                <th>Database</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {connections.map(conn => (
                <tr key={conn.id}>
                  <td>{conn.name}</td>
                  <td>{conn.server}:{conn.port}</td>
                  <td>{conn.database}</td>
                  <td>
                    <button
                      className="btn btn-success"
                      onClick={() => testMutation.mutate(conn.id)}
                      disabled={testMutation.isPending}
                      style={{ marginRight: '10px' }}
                    >
                      Test
                    </button>
                    <button
                      className="btn btn-danger"
                      onClick={() => deleteMutation.mutate(conn.id)}
                      disabled={deleteMutation.isPending}
                    >
                      Delete
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p>No connections yet. Create your first connection above.</p>
        )}

        {testMutation.data && (
          <div className={`alert ${testMutation.data.success ? 'alert-success' : 'alert-danger'}`}>
            {testMutation.data.message}
          </div>
        )}
      </div>
    </div>
  );
};

export default ConnectionsPage;