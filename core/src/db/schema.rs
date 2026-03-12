//! Database Schema
//! 
//! Defines all database tables.

/// SQL statements for creating tables
pub const SCHEMA: &str = r#"
-- Application settings
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    encrypted INTEGER DEFAULT 0,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- AI Provider credentials (encrypted)
CREATE TABLE IF NOT EXISTS credentials (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    name TEXT NOT NULL,
    api_key_encrypted BLOB NOT NULL,
    api_base_url TEXT,
    model_preferences TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Inference logs
CREATE TABLE IF NOT EXISTS inference_logs (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    input_tokens INTEGER,
    output_tokens INTEGER,
    latency_ms INTEGER,
    status TEXT NOT NULL,
    error_message TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Vector collections
CREATE TABLE IF NOT EXISTS vec_collections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    dimension INTEGER NOT NULL,
    description TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Tasks
CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    parent_id TEXT,
    status TEXT NOT NULL,
    priority INTEGER DEFAULT 0,
    input TEXT NOT NULL,
    output TEXT,
    assigned_agent_id TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    completed_at TEXT
);

-- Agents
CREATE TABLE IF NOT EXISTS agents (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    system_prompt TEXT NOT NULL,
    tool_permissions TEXT NOT NULL,
    max_tokens INTEGER DEFAULT 4096,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Docker containers
CREATE TABLE IF NOT EXISTS containers (
    id TEXT PRIMARY KEY,
    task_id TEXT,
    image TEXT NOT NULL,
    status TEXT NOT NULL,
    container_id TEXT,
    mount_paths TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    stopped_at TEXT
);

-- Telegram whitelist
CREATE TABLE IF NOT EXISTS telegram_whitelist (
    id TEXT PRIMARY KEY,
    chat_id TEXT NOT NULL UNIQUE,
    username TEXT,
    allowed_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Email whitelist
CREATE TABLE IF NOT EXISTS email_whitelist (
    id TEXT PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    allowed_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Trigger logs
CREATE TABLE IF NOT EXISTS trigger_logs (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL,
    sender TEXT NOT NULL,
    message_preview TEXT,
    action_taken TEXT,
    task_id TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Search history
CREATE TABLE IF NOT EXISTS search_history (
    id TEXT PRIMARY KEY,
    query TEXT NOT NULL,
    results_json TEXT,
    embedded INTEGER DEFAULT 0,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Indexes
CREATE INDEX IF NOT EXISTS idx_inference_logs_provider ON inference_logs(provider);
CREATE INDEX IF NOT EXISTS idx_inference_logs_created ON inference_logs(created_at);
CREATE INDEX IF NOT EXISTS idx_tasks_parent ON tasks(parent_id);
CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
CREATE INDEX IF NOT EXISTS idx_search_history_created ON search_history(created_at);
"#;
