//! VFS Operations
//! 
//! Provides secure file system operations with permission checking.

use super::{Permission, VfsConfig, VfsError};
use std::fs;
use std::path::{Path, PathBuf};

/// Virtual File System handler
/// 
/// Provides methods for secure file operations that respect the VFS permissions.
pub struct Vfs {
    config: VfsConfig,
    /// Working directory for relative paths
    working_dir: PathBuf,
}

impl Vfs {
    /// Create a new Vfs instance with the given configuration
    pub fn new(config: VfsConfig) -> Self {
        let working_dir = std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."));
        
        Self { config, working_dir }
    }
    
    /// Create a new Vfs instance with a specific working directory
    pub fn with_working_dir(config: VfsConfig, working_dir: PathBuf) -> Self {
        Self { config, working_dir }
    }
    
    /// Resolve a potentially relative path to an absolute path
    fn resolve_path(&self, path: &Path) -> PathBuf {
        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.working_dir.join(path)
        }
    }
    
    /// Check permission for a path, returning an error if not allowed
    fn check_permission(&self, path: &Path, required: Permission) -> Result<PathBuf, VfsError> {
        let resolved = self.resolve_path(path);
        
        // Check if path is allowed
        if !self.config.is_allowed(&resolved) {
            return Err(VfsError::PathNotAllowed(resolved));
        }
        
        // Check if we have the required permission
        let has_permission = self.config.get_permission(&resolved)
            .map(|p| p >= required)
            .unwrap_or(false);
        
        if !has_permission {
            let current = self.config.get_permission(&resolved)
                .unwrap_or(Permission::Read);
            return Err(VfsError::PermissionDenied(resolved, required, current));
        }
        
        Ok(resolved)
    }
    
    /// Read a file's contents
    pub fn read_file(&self, path: &Path) -> Result<Vec<u8>, VfsError> {
        let resolved = self.check_permission(path, Permission::Read)?;
        fs::read(&resolved).map_err(VfsError::Io)
    }
    
    /// Read a file as string
    pub fn read_to_string(&self, path: &Path) -> Result<String, VfsError> {
        let resolved = self.check_permission(path, Permission::Read)?;
        fs::read_to_string(&resolved).map_err(VfsError::Io)
    }
    
    /// Write data to a file
    pub fn write_file(&self, path: &Path, data: &[u8]) -> Result<(), VfsError> {
        let resolved = self.check_permission(path, Permission::ReadWrite)?;
        
        // Ensure parent directory exists
        if let Some(parent) = resolved.parent() {
            fs::create_dir_all(parent)?;
        }
        
        fs::write(&resolved, data).map_err(VfsError::Io)
    }
    
    /// Write a string to a file
    pub fn write_string(&self, path: &Path, content: &str) -> Result<(), VfsError> {
        self.write_file(path, content.as_bytes())
    }
    
    /// Create a directory
    pub fn create_dir(&self, path: &Path) -> Result<(), VfsError> {
        let resolved = self.check_permission(path, Permission::ReadWrite)?;
        fs::create_dir_all(&resolved).map_err(VfsError::Io)
    }
    
    /// List directory contents
    pub fn list_dir(&self, path: &Path) -> Result<Vec<PathBuf>, VfsError> {
        let resolved = self.check_permission(path, Permission::Read)?;
        
        let mut entries = Vec::new();
        for entry in fs::read_dir(&resolved)? {
            let entry = entry?;
            entries.push(entry.path());
        }
        
        Ok(entries)
    }
    
    /// Check if a path exists
    pub fn exists(&self, path: &Path) -> bool {
        let resolved = self.resolve_path(path);
        resolved.exists()
    }
    
    /// Check if path is a directory
    pub fn is_dir(&self, path: &Path) -> bool {
        let resolved = self.resolve_path(path);
        resolved.is_dir()
    }
    
    /// Get file metadata
    pub fn metadata(&self, path: &Path) -> Result<fs::Metadata, VfsError> {
        let resolved = self.check_permission(path, Permission::Read)?;
        fs::metadata(&resolved).map_err(VfsError::Io)
    }
    
    /// Remove a file
    pub fn remove_file(&self, path: &Path) -> Result<(), VfsError> {
        let resolved = self.check_permission(path, Permission::ReadWrite)?;
        fs::remove_file(&resolved).map_err(VfsError::Io)
    }
    
    /// Remove a directory
    pub fn remove_dir(&self, path: &Path) -> Result<(), VfsError> {
        let resolved = self.check_permission(path, Permission::ReadWrite)?;
        fs::remove_dir_all(&resolved).map_err(VfsError::Io)
    }
    
    /// Copy a file
    pub fn copy(&self, src: &Path, dst: &Path) -> Result<(), VfsError> {
        let src_resolved = self.check_permission(src, Permission::Read)?;
        let dst_resolved = self.check_permission(dst, Permission::ReadWrite)?;
        fs::copy(&src_resolved, &dst_resolved).map_err(VfsError::Io)?;
        Ok(())
    }
    
    /// Get the current working directory
    pub fn working_directory(&self) -> &Path {
        &self.working_dir
    }
    
    /// Set a new working directory
    pub fn set_working_dir(&mut self, path: &Path) -> Result<(), VfsError> {
        let resolved = self.check_permission(path, Permission::Read)?;
        if !resolved.is_dir() {
            return Err(VfsError::InvalidPath("Not a directory".to_string()));
        }
        self.working_dir = resolved;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tempfile::TempDir;
    
    fn create_test_config(temp_dir: &TempDir) -> VfsConfig {
        let mut paths = HashMap::new();
        paths.insert(temp_dir.path().to_string_lossy().to_string(), "rw".to_string());
        VfsConfig::new(paths)
    }
    
    #[test]
    fn test_read_write() {
        let temp_dir = TempDir::new().unwrap();
        let config = create_test_config(&temp_dir);
        let vfs = Vfs::new(config);
        
        let test_file = temp_dir.path().join("test.txt");
        
        // Write
        vfs.write_string(&test_file, "Hello, World!").unwrap();
        
        // Read
        let content = vfs.read_to_string(&test_file).unwrap();
        assert_eq!(content, "Hello, World!");
    }
    
    #[test]
    fn test_permission_denied() {
        let temp_dir = TempDir::new().unwrap();
        let mut paths = HashMap::new();
        paths.insert(temp_dir.path().to_string_lossy().to_string(), "r".to_string());
        let config = VfsConfig::new(paths);
        let vfs = Vfs::new(config);
        
        let test_file = temp_dir.path().join("test.txt");
        
        // Create file first
        std::fs::write(&test_file, "test").unwrap();
        
        // Try to write - should fail
        assert!(vfs.write_string(&test_file, "Hello").is_err());
    }
}
