//! VFS Permissions
//! 
//! Defines permission models for the Virtual File System.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

/// Permission level for file operations
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Permission {
    /// Read-only permission
    Read,
    /// Read and write permission
    ReadWrite,
}

impl std::fmt::Display for Permission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Permission::Read => write!(f, "r"),
            Permission::ReadWrite => write!(f, "rw"),
        }
    }
}

/// Represents permission for a specific path
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathPermission {
    /// The base path this permission applies to
    pub path: PathBuf,
    /// The permission level
    pub permission: Permission,
}

impl PathPermission {
    /// Check if this permission applies to the given path
    pub fn applies_to(&self, target: &Path) -> bool {
        target.starts_with(&self.path)
    }
}

/// VFS Configuration - defines allowed directories and their permissions
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VfsConfig {
    /// Map of path -> permission string ("r" or "rw")
    #[serde(default)]
    pub allowed_paths: HashMap<String, String>,
}

impl VfsConfig {
    /// Create a new VFS config from a map of paths to permissions
    pub fn new(allowed_paths: HashMap<String, String>) -> Self {
        Self { allowed_paths }
    }
    
    /// Load VFS config from a JSON file
    pub fn from_file(path: &Path) -> Result<Self, std::io::Error> {
        let content = std::fs::read_to_string(path)?;
        let config: VfsConfig = serde_json::from_str(&content)?;
        Ok(config)
    }
    
    /// Get the permission for a given path
    pub fn get_permission(&self, path: &Path) -> Option<Permission> {
        // Find the longest matching prefix
        let mut best_match: Option<(&String, &String)> = None;
        
        for (allowed_path, perm_str) in &self.allowed_paths {
            let allowed = Path::new(allowed_path);
            if path.starts_with(allowed) {
                // Check if this is a better match (longer path = more specific)
                match &best_match {
                    None => best_match = Some((allowed_path, perm_str)),
                    Some((best_path, _)) if allowed_path.len() > best_path.len() => {
                        best_match = Some((allowed_path, perm_str));
                    }
                    _ => {}
                }
            }
        }
        
        best_match.map(|(_, perm_str)| match perm_str.as_str() {
            "rw" => Permission::ReadWrite,
            _ => Permission::Read,
        })
    }
    
    /// Check if a path is allowed (has any permission)
    pub fn is_allowed(&self, path: &Path) -> bool {
        self.get_permission(path).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    
    #[test]
    fn test_permission_from_string() {
        let mut paths = HashMap::new();
        paths.insert("/home/user/documents".to_string(), "rw".to_string());
        paths.insert("/home/user/downloads".to_string(), "r".to_string());
        
        let config = VfsConfig::new(paths);
        
        assert_eq!(config.get_permission(Path::new("/home/user/documents/file.txt")), Some(Permission::ReadWrite));
        assert_eq!(config.get_permission(Path::new("/home/user/downloads/file.txt")), Some(Permission::Read));
        assert_eq!(config.get_permission(Path::new("/home/user/other/file.txt")), None);
    }
}
