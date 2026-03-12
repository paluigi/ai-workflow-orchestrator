//! Waterfall Routing
//! 
//! Provides automatic fallback routing between AI providers.

use super::types::*;

/// Waterfall configuration - ordered list of providers to try
#[derive(Debug, Clone)]
pub struct WaterfallConfig {
    /// Ordered list of (provider, model) tuples to try
    pub providers: Vec<(Provider, String)>,
    /// Delay between provider attempts (ms)
    #[allow(dead_code)]
    pub delay_ms: u64,
}

impl WaterfallConfig {
    /// Create a new waterfall config
    pub fn new(providers: Vec<(Provider, String)>) -> Self {
        Self {
            providers,
            delay_ms: 1000,
        }
    }
    
    /// Add a provider to the waterfall
    pub fn with_provider(mut self, provider: Provider, model: String) -> Self {
        self.providers.push((provider, model));
        self
    }
}
