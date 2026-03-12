//! Docker execution module
//! 
//! Provides container lifecycle management and volume mounting capabilities.

pub mod container;
pub mod mount;

use thiserror::Error;

/// Docker Error types
#[derive(Debug, Error)]
pub enum DockerError {
    #[error("Container not found: {0}")]
    ContainerNotFound(String),
    
    #[error("Image not found: {0}")]
    ImageNotFound(String),
    
    #[error("Connection error: {0}")]
    ConnectionError(String),
    
    #[error("Execution error: {0}")]
    ExecutionError(String),
    
    #[error("Permission error: {0}")]
    PermissionError(String),
}

impl serde::Serialize for DockerError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
