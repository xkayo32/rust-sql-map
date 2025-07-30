import React, { useState } from 'react';
import { CreateConnectionRequest } from '../services/api';

interface ConnectionFormProps {
  onSubmit: (data: CreateConnectionRequest) => void;
  isLoading: boolean;
}

const ConnectionForm: React.FC<ConnectionFormProps> = ({ onSubmit, isLoading }) => {
  const [formData, setFormData] = useState<CreateConnectionRequest>({
    name: '',
    server: '',
    port: 1433,
    database: '',
    username: '',
    password: '',
    trust_cert: true,
  });

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    onSubmit(formData);
  };

  const handleChange = (e: React.ChangeEvent<HTMLInputElement>) => {
    const { name, value, type, checked } = e.target;
    setFormData(prev => ({
      ...prev,
      [name]: type === 'checkbox' ? checked : type === 'number' ? Number(value) : value
    }));
  };

  return (
    <form onSubmit={handleSubmit} className="card">
      <h3>New Connection</h3>
      
      <div className="form-group">
        <label className="form-label">Connection Name</label>
        <input
          type="text"
          name="name"
          className="form-input"
          value={formData.name}
          onChange={handleChange}
          required
        />
      </div>

      <div style={{ display: 'grid', gridTemplateColumns: '2fr 1fr', gap: '10px' }}>
        <div className="form-group">
          <label className="form-label">Server</label>
          <input
            type="text"
            name="server"
            className="form-input"
            value={formData.server}
            onChange={handleChange}
            placeholder="localhost"
            required
          />
        </div>

        <div className="form-group">
          <label className="form-label">Port</label>
          <input
            type="number"
            name="port"
            className="form-input"
            value={formData.port}
            onChange={handleChange}
            required
          />
        </div>
      </div>

      <div className="form-group">
        <label className="form-label">Database</label>
        <input
          type="text"
          name="database"
          className="form-input"
          value={formData.database}
          onChange={handleChange}
          required
        />
      </div>

      <div className="form-group">
        <label className="form-label">Username</label>
        <input
          type="text"
          name="username"
          className="form-input"
          value={formData.username}
          onChange={handleChange}
          required
        />
      </div>

      <div className="form-group">
        <label className="form-label">Password</label>
        <input
          type="password"
          name="password"
          className="form-input"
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

      <button type="submit" className="button" disabled={isLoading}>
        {isLoading ? 'Creating...' : 'Create Connection'}
      </button>
    </form>
  );
};

export default ConnectionForm;