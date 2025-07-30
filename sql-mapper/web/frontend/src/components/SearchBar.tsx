import React, { useState } from 'react';

interface SearchBarProps {
  onSearch: (query: string, searchType: 'table_name' | 'column_name' | 'all') => void;
}

const SearchBar: React.FC<SearchBarProps> = ({ onSearch }) => {
  const [query, setQuery] = useState('');
  const [searchType, setSearchType] = useState<'table_name' | 'column_name' | 'all'>('all');

  const handleSearch = (e: React.FormEvent) => {
    e.preventDefault();
    onSearch(query, searchType);
  };

  const handleClear = () => {
    setQuery('');
    onSearch('', searchType);
  };

  return (
    <form onSubmit={handleSearch}>
      <h3>Search</h3>
      <div style={{ display: 'flex', gap: '10px', alignItems: 'flex-end' }}>
        <div className="form-group" style={{ flex: 1 }}>
          <label className="form-label">Search Query</label>
          <input
            type="text"
            className="form-input"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Enter table or column name..."
          />
        </div>
        
        <div className="form-group">
          <label className="form-label">Search In</label>
          <select
            className="form-input"
            value={searchType}
            onChange={(e) => setSearchType(e.target.value as any)}
          >
            <option value="all">All</option>
            <option value="table_name">Table Names</option>
            <option value="column_name">Column Names</option>
          </select>
        </div>
        
        <button type="submit" className="button">
          Search
        </button>
        
        {query && (
          <button
            type="button"
            className="button button-secondary"
            onClick={handleClear}
          >
            Clear
          </button>
        )}
      </div>
    </form>
  );
};

export default SearchBar;