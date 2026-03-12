//! AI Workflow Orchestrator - Core Library
//! 
//! A cross-platform desktop application for orchestrating complex AI workflows.

pub mod vfs;
pub mod docker;
pub mod ai;
pub mod memory;
pub mod agents;
pub mod external;
pub mod db;

use anyhow::Result;
use tracing::info;

/// Initialize the core library
pub async fn init() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"))
        )
        .init();
    
    info!("AI Workflow Orchestrator Core initialized");
    Ok(())
}
