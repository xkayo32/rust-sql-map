import React, { useState } from 'react';
import { useParams } from 'react-router-dom';
import { useQuery, useMutation } from '@tanstack/react-query';
import { mappingsApi } from '../api/mappings';
import TableDetails from '../components/TableDetails';

const MappingDetailPage: React.FC = () => {
  const { id } = useParams<{ id: string }>();
  const [searchTerm, setSearchTerm] = useState('');
  const [selectedTable, setSelectedTable] = useState<any>(null);
  const [outputFormat, setOutputFormat] = useState<string[]>(['markdown']);

  const { data: mapping, isLoading } = useQuery({
    queryKey: ['mapping', id],
    queryFn: () => mappingsApi.get(id!),
    enabled: !!id,
  });

  const generateOutputMutation = useMutation({
    mutationFn: (formats: string[]) => mappingsApi.generateOutput(id!, formats),
  });

  if (isLoading || !mapping) {
    return <div className="container"><div className="loading">Loading...</div></div>;
  }

  const filteredSchemas = mapping.database_data.schemas.map(schema => ({
    ...schema,
    tables: schema.tables.filter(table =>
      table.name.toLowerCase().includes(searchTerm.toLowerCase()) ||
      table.columns.some(col => col.name.toLowerCase().includes(searchTerm.toLowerCase()))
    ),
  })).filter(schema => schema.tables.length > 0);

  const handleGenerateOutput = () => {
    generateOutputMutation.mutate(outputFormat);
  };

  const handleDownload = (format: string, content: string) => {
    const blob = new Blob([content], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `database_${format}.${format === 'plantuml' ? 'puml' : format}`;
    document.body.appendChild(a);
    a.click();
    document.body.removeChild(a);
    URL.revokeObjectURL(url);
  };

  return (
    <div className="container">
      <h1>Database: {mapping.database_data.name}</h1>

      <div className="card">
        <h2>Export Options</h2>
        <div style={{ display: 'flex', gap: '20px', marginBottom: '20px' }}>
          <label>
            <input
              type="checkbox"
              checked={outputFormat.includes('json')}
              onChange={(e) => {
                if (e.target.checked) {
                  setOutputFormat([...outputFormat, 'json']);
                } else {
                  setOutputFormat(outputFormat.filter(f => f !== 'json'));
                }
              }}
            />
            JSON
          </label>
          <label>
            <input
              type="checkbox"
              checked={outputFormat.includes('markdown')}
              onChange={(e) => {
                if (e.target.checked) {
                  setOutputFormat([...outputFormat, 'markdown']);
                } else {
                  setOutputFormat(outputFormat.filter(f => f !== 'markdown'));
                }
              }}
            />
            Markdown
          </label>
          <label>
            <input
              type="checkbox"
              checked={outputFormat.includes('plantuml')}
              onChange={(e) => {
                if (e.target.checked) {
                  setOutputFormat([...outputFormat, 'plantuml']);
                } else {
                  setOutputFormat(outputFormat.filter(f => f !== 'plantuml'));
                }
              }}
            />
            PlantUML
          </label>
        </div>
        <button
          className="btn"
          onClick={handleGenerateOutput}
          disabled={generateOutputMutation.isPending || outputFormat.length === 0}
        >
          {generateOutputMutation.isPending ? 'Generating...' : 'Generate Output'}
        </button>

        {generateOutputMutation.data && (
          <div style={{ marginTop: '20px' }}>
            <h3>Generated Files:</h3>
            {Object.entries(generateOutputMutation.data).map(([format, content]) => (
              <button
                key={format}
                className="btn btn-success"
                onClick={() => handleDownload(format, content)}
                style={{ marginRight: '10px' }}
              >
                Download {format.toUpperCase()}
              </button>
            ))}
          </div>
        )}
      </div>

      <div className="card">
        <h2>Database Structure</h2>
        <div className="form-group">
          <input
            type="text"
            className="form-control"
            placeholder="Search tables or columns..."
            value={searchTerm}
            onChange={(e) => setSearchTerm(e.target.value)}
          />
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: '300px 1fr', gap: '20px' }}>
          <div>
            <h3>Tables</h3>
            <div style={{ maxHeight: '600px', overflowY: 'auto' }}>
              {filteredSchemas.map(schema => (
                <div key={schema.name} style={{ marginBottom: '20px' }}>
                  <h4 style={{ margin: '10px 0' }}>{schema.name}</h4>
                  {schema.tables.map(table => (
                    <div
                      key={`${schema.name}.${table.name}`}
                      onClick={() => setSelectedTable(table)}
                      style={{
                        padding: '8px',
                        cursor: 'pointer',
                        backgroundColor: selectedTable?.name === table.name ? '#e3f2fd' : 'transparent',
                        borderRadius: '4px',
                        marginBottom: '4px',
                      }}
                    >
                      {table.name}
                    </div>
                  ))}
                </div>
              ))}
            </div>
          </div>

          <div>
            {selectedTable ? (
              <TableDetails table={selectedTable} />
            ) : (
              <p style={{ color: '#666' }}>Select a table to view details</p>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};

export default MappingDetailPage;