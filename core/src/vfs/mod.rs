//! Virtual File System (VFS) module
//! 
//! Provides secure file system access with per-directory R/W/RO permissions.

pub mod permissions;
pub mod operations;

pub use permissions::{Permission, PathPermission, VfsConfig};
pub use operations::Vfs;

use std::path::PathBuf;
use thiserror::Error;

/// VFS Error types
#[derive(Debug, thiserror::Error)]
pub enum VfsError {
    #[error("Path not allowed: {0}")]
    PathNotAllowed(PathBuf),
    
    #[error("Permission denied: {0} requires {1} but has {2}")]
    PermissionDenied(PathBuf, Permission, Permission),
    
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

impl serde::Serialize for VfsError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
