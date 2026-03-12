//! Agent Task
//! 
//! Defines task structures for multi-agent orchestration.

use serde::{Deserialize, Serialize};

/// Task status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

/// Task definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub parent_id: Option<String>,
    pub status: TaskStatus,
    pub priority: i32,
    pub input: String,
    pub output: Option<String>,
    pub assigned_agent_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
}

impl Task {
    /// Create a new task
    pub fn new(input: impl Into<String>) -> Self {
        let now = chrono::Utc::now().to_rfc3339();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            parent_id: None,
            status: TaskStatus::Pending,
            priority: 0,
            input: input.into(),
            output: None,
            assigned_agent_id: None,
            created_at: now.clone(),
            updated_at: now,
            completed_at: None,
        }
    }
}
