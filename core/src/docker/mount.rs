//! Docker Volume Mounts
//! 
//! Provides volume mount configuration for Docker containers.

use serde::{Deserialize, Serialize};

/// Volume mount configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeMount {
    /// Source path on host (must be from authorized VFS)
    pub source: String,
    /// Target path inside container
    pub target: String,
    /// Mount type
    #[serde(default)]
    pub mount_type: MountType,
    /// Read-only mount
    #[serde(default)]
    pub read_only: bool,
}

impl VolumeMount {
    /// Create a new volume mount
    pub fn new(source: impl Into<String>, target: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            target: target.into(),
            mount_type: MountType::Bind,
            read_only: false,
        }
    }
    
    /// Create a read-only mount
    pub fn read_only(mut self) -> Self {
        self.read_only = true;
        self
    }
}

/// Volume mount type
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MountType {
    #[default]
    Bind,
    Volume,
    Tmpfs,
}
