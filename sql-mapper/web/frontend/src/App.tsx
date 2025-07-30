import React from 'react';
import { BrowserRouter as Router, Routes, Route, NavLink } from 'react-router-dom';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import ConnectionsPage from './pages/ConnectionsPage';
import MappingsPage from './pages/MappingsPage';
import MappingDetailPage from './pages/MappingDetailPage';

const queryClient = new QueryClient();

function App() {
  return (
    <QueryClientProvider client={queryClient}>
      <Router>
        <div className="App">
          <nav className="nav">
            <div className="nav-container">
              <NavLink to="/" className="nav-brand">
                SQL Mapper
              </NavLink>
              <div className="nav-links">
                <NavLink to="/connections" className={({ isActive }) => `nav-link ${isActive ? 'active' : ''}`}>
                  Connections
                </NavLink>
                <NavLink to="/mappings" className={({ isActive }) => `nav-link ${isActive ? 'active' : ''}`}>
                  Mappings
                </NavLink>
              </div>
            </div>
          </nav>

          <Routes>
            <Route path="/" element={<ConnectionsPage />} />
            <Route path="/connections" element={<ConnectionsPage />} />
            <Route path="/mappings" element={<MappingsPage />} />
            <Route path="/mappings/:id" element={<MappingDetailPage />} />
          </Routes>
        </div>
      </Router>
    </QueryClientProvider>
  );
}

export default App;