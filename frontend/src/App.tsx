import { useState, useEffect } from 'react';

function App() {
  const [status, setStatus] = useState('Initializing...');

  useEffect(() => {
    setStatus('Ready');
  }, []);

  return (
    <div className="container">
      <header>
        <h1>AI Workflow Orchestrator</h1>
      </header>
      <main>
        <div className="card">
          <h2>Status</h2>
          <p className="status">{status}</p>
        </div>
        <div className="card">
          <h2>Quick Actions</h2>
          <div className="actions">
            <button disabled>New Task</button>
            <button disabled>Manage Agents</button>
            <button disabled>Settings</button>
          </div>
        </div>
      </main>
    </div>
  );
}

export default App;
