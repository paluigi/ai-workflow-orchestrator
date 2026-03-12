//! Docker Container management
//! 
//! Provides container lifecycle operations.

use serde::{Deserialize, Serialize};

/// Container status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ContainerStatus {
    Pending,
    Running,
    Stopped,
    Failed,
}

/// Docker container configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerConfig {
    /// Container image to use
    pub image: String,
    /// Container name (optional)
    pub name: Option<String>,
    /// Command to run
    pub command: Option<Vec<String>>,
    /// Environment variables
    pub env: Option<Vec<(String, String)>>,
    /// Working directory inside container
    pub working_dir: Option<String>,
    /// Mounted volumes
    pub mounts: Vec<super::mount::VolumeMount>,
}

impl ContainerConfig {
    /// Create a new container config
    pub fn new(image: impl Into<String>) -> Self {
        Self {
            image: image.into(),
            name: None,
            command: None,
            env: None,
            working_dir: None,
            mounts: Vec::new(),
        }
    }
    
    /// Set container name
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
    
    /// Set command
    pub fn with_command(mut self, command: Vec<String>) -> Self {
        self.command = Some(command);
        self
    }
    
    /// Add environment variable
    pub fn with_env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.get_or_insert_with(Vec::new)
            .push((key.into(), value.into()));
        self
    }
    
    /// Add volume mount
    pub fn with_mount(mut self, mount: super::mount::VolumeMount) -> Self {
        self.mounts.push(mount);
        self
    }
}

/// Container information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContainerInfo {
    /// Container ID
    pub id: String,
    /// Container name
    pub name: String,
    /// Image used
    pub image: String,
    /// Current status
    pub status: ContainerStatus,
    /// Created timestamp
    pub created: String,
}
