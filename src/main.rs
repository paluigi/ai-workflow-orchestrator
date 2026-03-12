//! AI Workflow Orchestrator - Main Entry Point
//! 
//! A cross-platform desktop application for orchestrating complex AI workflows.

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize the core
    ai_workflow_core::init().await?;
    
    println!("AI Workflow Orchestrator v{}", env!("CARGO_PKG_VERSION"));
    println!("Core initialized successfully!");
    
    Ok(())
}
