//! Telemetry & Logging
//! 
//! Provides inference logging and telemetry.

use chrono::{DateTime, Utc};

/// Inference log entry
#[derive(Debug, Clone)]
pub struct InferenceLog {
    pub id: String,
    pub provider: String,
    pub model: String,
    pub input_tokens: u32,
    pub output_tokens: u32,
    pub latency_ms: u64,
    pub status: InferenceStatus,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
}

/// Inference status
#[derive(Debug, Clone, PartialEq)]
pub enum InferenceStatus {
    Success,
    Error,
    Timeout,
}

impl std::fmt::Display for InferenceStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InferenceStatus::Success => write!(f, "success"),
            InferenceStatus::Error => write!(f, "error"),
            InferenceStatus::Timeout => write!(f, "timeout"),
        }
    }
}
