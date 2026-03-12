# Phase 0: Architectural Document
# AI Workflow Orchestrator - Cross-Platform Desktop Application

## 1. Crate Structure and Modules

### 1.1 Workspace Organization

```
ai-workflow-orchestrator/
├── Cargo.toml                 # Workspace manifest
├── src/
│   ├── main.rs               # Tauri entry point
│   └── lib.rs                # Core library root
├── core/                     # Core business logic crate
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── mod.rs
│       ├── vfs/              # Virtual File System
│       │   ├── mod.rs
│       │   ├── permissions.rs
│       │   └── operations.rs
│       ├── docker/           # Docker execution module
│       │   ├── mod.rs
│       │   ├── container.rs
│       │   └── mount.rs
│       ├── ai/               # AI Provider & Inference
│       │   ├── mod.rs
│       │   ├── providers/
│       │   │   ├── mod.rs
│       │   │   ├── openai.rs
│       │   │   ├── anthropic.rs
│       │   │   ├── gemini.rs
│       │   │   ├── mistral.rs
│       │   │   ├── groq.rs
│       │   │   ├── cerebras.rs
│       │   │   ├── openrouter.rs
│       │   │   ├── together.rs
│       │   │   └── ollama.rs
│       │   ├── waterfall.rs  # Waterfall routing logic
│       │   └── types.rs      # Inference types
│       ├── tools/            # Tooling & Skills
│       │   ├── mod.rs
│       │   ├── search/
│       │   │   ├── mod.rs
│       │   │   ├── tavily.rs
│       │   │   ├── brave.rs
│       │   │   └── ddg.rs
│       │   ├── browser/
│       │   │   ├── mod.rs
│       │   │   └── playwright.rs
│       │   └── skills/
│       │       ├── mod.rs
│       │       ├── loader.rs
│       │       └── orchestrator.rs
│       ├── memory/           # Multi-Layer Memory & RAG
│       │   ├── mod.rs
│       │   ├── short_term.rs
│       │   ├── vector.rs
│       │   ├── relational.rs
│       │   └── telemetry.rs
│       ├── agents/           # Multi-Agent Orchestration
│       │   ├── mod.rs
│       │   ├── orchestrator.rs
│       │   ├── task.rs
│       │   └── sub_agent.rs
│       ├── external/         # External triggers
│       │   ├── mod.rs
│       │   ├── telegram.rs
│       │   └── email.rs
│       └── db/               # Database layer
│           ├── mod.rs
│           ├── schema.rs
│           └── migrations.rs
├── frontend/                 # Tauri frontend (React or Svelte)
│   ├── package.json
│   ├── src/
│   └── ...
└── scripts/                  # Build/utility scripts
```

### 1.2 Module Responsibilities

| Module | Responsibility |
|--------|----------------|
| `vfs` | Virtual File System with per-directory R/W/RO permissions |
| `docker` | Container lifecycle management, volume mounting |
| `ai` | Provider abstraction, credential management, waterfall routing |
| `tools/search` | Tavily, Brave, DuckDuckGo integration with fallback |
| `tools/browser` | Playwright CLI automation |
| `tools/skills` | JSON-RPC over stdio skill orchestration |
| `memory` | SQLite + sqlite-vec for vector/relational storage |
| `agents` | Task decomposition, sub-agent spawning |
| `external` | Telegram/Email listeners with whitelisting |
| `db` | Database schema, migrations, connection pooling |

---

## 2. Unified SQLite/sqlite-vec Database Schema

### 2.1 Core Tables

```sql
-- Application settings and configuration
CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    encrypted INTEGER DEFAULT 0,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- AI Provider credentials (encrypted)
CREATE TABLE credentials (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,           -- 'openai', 'anthropic', 'custom', etc.
    name TEXT NOT NULL,              -- User-defined name
    api_key_encrypted BLOB NOT NULL,
    api_base_url TEXT,               -- For custom OpenAI-compatible endpoints
    model_preferences TEXT,          -- JSON array of preferred models
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Inference history and telemetry
CREATE TABLE inference_logs (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    model TEXT NOT NULL,
    input_tokens INTEGER,
    output_tokens INTEGER,
    latency_ms INTEGER,
    status TEXT NOT NULL,            -- 'success', 'error', 'timeout'
    error_message TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Vector memory collections (using sqlite-vec)
CREATE TABLE vec_collections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    dimension INTEGER NOT NULL,
    description TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Vector embeddings (sqlite-vec table)
CREATE VIRTUAL TABLE vec_embeddings USING vec0(
    collection_id TEXT NOT NULL,
    id TEXT NOT NULL,
    embedding FLOAT[],
    metadata TEXT,
    PRIMARY KEY (collection_id, id),
    FOREIGN KEY (collection_id) REFERENCES vec_collections(id)
);

-- Task structures for multi-agent orchestration
CREATE TABLE tasks (
    id TEXT PRIMARY KEY,
    parent_id TEXT,                   -- For sub-tasks
    status TEXT NOT NULL,            -- 'pending', 'running', 'completed', 'failed'
    priority INTEGER DEFAULT 0,
    input TEXT NOT NULL,
    output TEXT,
    assigned_agent_id TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP,
    completed_at TEXT,
    FOREIGN KEY (parent_id) REFERENCES tasks(id)
);

-- Agent definitions
CREATE TABLE agents (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    system_prompt TEXT NOT NULL,
    tool_permissions TEXT NOT NULL,  -- JSON array of allowed tools
    max_tokens INTEGER DEFAULT 4096,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Docker container management
CREATE TABLE containers (
    id TEXT PRIMARY KEY,
    task_id TEXT,
    image TEXT NOT NULL,
    status TEXT NOT NULL,            -- 'pending', 'running', 'stopped', 'failed'
    container_id TEXT,               -- Docker container ID
    mount_paths TEXT,                 -- JSON array of mounted VFS paths
    created_at TEXT DEFAULT CURRENT_TIMESTAMP,
    stopped_at TEXT,
    FOREIGN KEY (task_id) REFERENCES tasks(id)
);

-- External communication triggers
CREATE TABLE telegram_whitelist (
    id TEXT PRIMARY KEY,
    chat_id TEXT NOT NULL UNIQUE,
    username TEXT,
    allowed_at TEXT DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE email_whitelist (
    id TEXT PRIMARY KEY,
    email TEXT NOT NULL UNIQUE,
    allowed_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- External trigger logs
CREATE TABLE trigger_logs (
    id TEXT PRIMARY KEY,
    source TEXT NOT NULL,            -- 'telegram', 'email'
    sender TEXT NOT NULL,
    message_preview TEXT,
    action_taken TEXT,
    task_id TEXT,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

-- Search history (for RAG deduplication)
CREATE TABLE search_history (
    id TEXT PRIMARY KEY,
    query TEXT NOT NULL,
    results_json TEXT,
    embedded INTEGER DEFAULT 0,
    created_at TEXT DEFAULT CURRENT_TIMESTAMP
);
```

### 2.2 Indexes

```sql
-- Inference logs queries
CREATE INDEX idx_inference_logs_provider ON inference_logs(provider);
CREATE INDEX idx_inference_logs_created ON inference_logs(created_at);

-- Task queries
CREATE INDEX idx_tasks_parent ON tasks(parent_id);
CREATE INDEX idx_tasks_status ON tasks(status);

-- Vector search
CREATE INDEX idx_vec_embeddings_collection ON vec_embeddings(collection_id);

-- Search history
CREATE INDEX idx_search_history_created ON search_history(created_at);
```

---

## 3. JSON-RPC over stdio Communication Design

### 3.1 Protocol Overview

The skill orchestration uses JSON-RPC 2.0 over stdio for bidirectional communication between the Rust core and skill CLI executables.

**Communication Pattern:**
```
Rust Core (Parent) <-- stdio --> Skill CLI (Child)
```

- **stdin**: Receives JSON-RPC requests from Rust core
- **stdout**: Sends JSON-RPC responses/notifications to Rust core
- **stderr**: Logging output (not part of protocol)

### 3.2 Request/Response Format

**Request (Rust → Skill):**
```json
{
    "jsonrpc": "2.0",
    "id": "uuid-string",
    "method": "execute",
    "params": {
        "skill_name": "string",
        "input": {
            // Skill-specific input parameters
        },
        "context": {
            "working_directory": "/path/to/workspace",
            "env_vars": {
                "KEY": "value"
            }
        }
    }
}
```

**Response (Skill → Rust):**
```json
{
    "jsonrpc": "2.0",
    "id": "uuid-string",
    "result": {
        "output": "string",
        "artifacts": [
            {
                "type": "file",
                "path": "/path/to/file",
                "content": "base64-encoded..."
            }
        ]
    }
}
```

**Error Response:**
```json
{
    "jsonrpc": "2.0",
    "id": "uuid-string",
    "error": {
        "code": -32000,
        "message": "Error description",
        "data": {
            "details": "Additional error context"
        }
    }
}
```

### 3.3 Notification Events (Bidirectional)

**Progress Notification (Skill → Rust):**
```json
{
    "jsonrpc": "2.0",
    "method": "progress",
    "params": {
        "stage": "downloading",
        "progress": 0.5,
        "message": "Downloading model weights..."
    }
}
```

**Log Notification (Skill → Rust):**
```json
{
    "jsonrpc": "2.0",
    "method": "log",
    "params": {
        "level": "info",
        "message": "Processing input..."
    }
}
```

### 3.4 Error Codes

| Code | Meaning |
|------|---------|
| -32000 | Execution error |
| -32001 | Invalid input |
| -32002 | Timeout |
| -32003 | Resource not found |
| -32004 | Permission denied |

### 3.5 Skill Directory Structure

```
skills/
├── skill_name_1/
│   ├── manifest.yaml          # Skill metadata
│   ├── prompt.md              # AI instructions
│   └── cli.py                 # Executable (or .sh, .ts)
├── skill_name_2/
│   ├── manifest.yaml
│   ├── prompt.md
│   └── cli.ts
└── ...
```

**manifest.yaml:**
```yaml
name: "audio_transcribe"
version: "1.0.0"
description: "Transcribe audio files to text"
runtime: "python3"  # or "node", "bash"
entry_point: "cli.py"
input_schema:
  type: object
  properties:
    audio_path:
      type: string
      description: "Path to audio file"
  required: ["audio_path"]
output_schema:
  type: object
  properties:
    transcript:
      type: string
    duration:
      type: number
```

---

## 4. Security Considerations

### 4.1 Credential Encryption

- API keys stored using AES-256-GCM encryption
- Encryption key derived from machine-specific secret (Tauri keyring)
- No plaintext credentials in database or logs

### 4.2 VFS Permissions Model

```
User Config:
{
  "/home/user/documents": "rw",   // Read-Write
  "/home/user/downloads": "r",    // Read-Only
  "/tmp/ai-workflow": "rw"       // Read-Write (temp)
}

Enforcement:
- All file operations checked against allowed paths
- Write operations blocked on "r" paths
- Symbolic links followed but validated
```

### 4.3 External Trigger Whitelisting

- Telegram: Only whitelisted chat_ids can trigger actions
- Email: Only whitelisted sender emails accepted
- Unknown senders: Messages ignored/deleted automatically

---

## 5. Data Flow Diagrams

### 5.1 Inference Request Flow

```
User Request
    ↓
Frontend (Tauri)
    ↓ (IPC)
Orchestrator Agent
    ↓
Vector Memory Check (RAG)
    ↓ (miss)
Tool Selection
    ↓
AI Inference (Waterfall)
    ↓ [provider1 fails]
    ↓ [provider2 success]
Response
    ↓
Update Vector Memory
    ↓
Frontend Display
```

### 5.2 Skill Execution Flow

```
Skill Request
    ↓
Load Skill Manifest
    ↓
Spawn Child Process (stdio)
    ↓
Send JSON-RPC Request
    ↓
Skill Executes
    ↓
JSON-RPC Response
    ↓
Parse & Validate Output
    ↓
Return to Orchestrator
```

---

## 6. Technology Choices

| Component | Technology | Rationale |
|-----------|------------|-----------|
| GUI Framework | Tauri 2.x | Lightweight, Rust-native, cross-platform |
| Frontend | Svelte or React | Minimal, reactive UI |
| HTTP Client | reqwest | Async Rust HTTP |
| Database | SQLite + sqlite-vec | Local, vector-capable |
| Serialization | serde + serde_json | Rust standard |
| Async Runtime | tokio | Mature, widely-used |
| Docker | bollard (async Docker API) | Native Rust Docker client |

---

## 7. Phase Dependencies

```
Phase 1: Tauri scaffolding, basic Rust core structure, VFS
    ↓
Phase 2: SQLite + sqlite-vec setup and schemas
    ↓
Phase 3: AI Provider logic (Waterfall, custom endpoints)
    ↓
Phase 4: Tooling, Skills orchestration, Docker execution
    ↓
Phase 5: Multi-Agent Orchestration logic
    ↓
Phase 6: External triggers (Telegram/Email), Frontend UI
```

---

*Document Version: 0.1*
*Last Updated: 2026-03-12*
