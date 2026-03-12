//! AI Inference Types
//! 
//! Defines types for AI inference requests and responses.

use serde::{Deserialize, Serialize};

/// Supported AI providers
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    OpenAI,
    Anthropic,
    Gemini,
    Mistral,
    Groq,
    Cerebras,
    OpenRouter,
    Together,
    Ollama,
    Custom, // For user-defined OpenAI-compatible endpoints
}

impl std::fmt::Display for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Provider::OpenAI => write!(f, "openai"),
            Provider::Anthropic => write!(f, "anthropic"),
            Provider::Gemini => write!(f, "gemini"),
            Provider::Mistral => write!(f, "mistral"),
            Provider::Groq => write!(f, "groq"),
            Provider::Cerebras => write!(f, "cerebras"),
            Provider::OpenRouter => write!(f, "openrouter"),
            Provider::Together => write!(f, "together"),
            Provider::Ollama => write!(f, "ollama"),
            Provider::Custom => write!(f, "custom"),
        }
    }
}

/// Inference request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceRequest {
    /// Provider to use
    pub provider: Provider,
    /// Model identifier
    pub model: String,
    /// Input prompt/messages
    pub messages: Vec<Message>,
    /// Maximum tokens in response
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
    /// Temperature for sampling
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    /// Optional provider-specific parameters
    #[serde(default)]
    pub extra_params: serde_json::Value,
}

fn default_max_tokens() -> u32 { 4096 }
fn default_temperature() -> f32 { 0.7 }

/// Chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Role (system, user, assistant)
    pub role: MessageRole,
    /// Message content
    pub content: String,
    /// Optional name for user messages
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Message role
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    System,
    User,
    Assistant,
}

/// Inference response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceResponse {
    /// Content of the response
    pub content: String,
    /// Model that generated the response
    pub model: String,
    /// Provider that generated the response
    pub provider: Provider,
    /// Number of input tokens
    pub input_tokens: u32,
    /// Number of output tokens
    pub output_tokens: u32,
    /// Latency in milliseconds
    pub latency_ms: u64,
    /// Finish reason
    pub finish_reason: FinishReason,
}

/// Finish reason for the response
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FinishReason {
    Stop,
    Length,
    ContentFilter,
    Error,
}

/// Inference error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InferenceError {
    /// Error code
    pub code: i32,
    /// Error message
    pub message: String,
    /// Optional details
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

impl std::fmt::Display for InferenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}
