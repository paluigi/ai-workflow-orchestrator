//! Anthropic Provider
//! 
//! Implementation for Anthropic API (placeholder).

use crate::ai::types::*;
use async_trait::async_trait;
use crate::db::InferenceEngine;

/// Anthropic provider
pub struct AnthropicProvider {
    api_key: String,
}

impl AnthropicProvider {
    pub fn new(api_key: String) -> Self {
        Self { api_key }
    }
}

#[async_trait]
impl InferenceEngine for AnthropicProvider {
    async fn infer(&self, request: InferenceRequest) -> Result<InferenceResponse, InferenceError> {
        todo!("Anthropic inference implementation")
    }
    
    fn provider_name(&self) -> &str {
        "anthropic"
    }
}
