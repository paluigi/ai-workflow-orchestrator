//! Short-term / Working Memory
//! 
//! Markdown scratchpad for agent working memory.

use std::path::PathBuf;

/// Working memory manager
pub struct WorkingMemory {
    /// Path to the scratchpad file
    scratchpad_path: PathBuf,
    /// Maximum tokens (for future truncation)
    max_tokens: u32,
}

impl WorkingMemory {
    /// Create a new working memory instance
    pub fn new(scratchpad_path: PathBuf) -> Self {
        Self {
            scratchpad_path,
            max_tokens: 8192,
        }
    }
    
    /// Read current scratchpad content
    pub fn read(&self) -> Result<String, std::io::Error> {
        std::fs::read_to_string(&self.scratchpad_path)
    }
    
    /// Write to scratchpad
    pub fn write(&self, content: &str) -> Result<(), std::io::Error> {
        std::fs::write(&self.scratchpad_path, content)
    }
    
    /// Append to scratchpad
    pub fn append(&self, content: &str) -> Result<(), std::io::Error> {
        use std::io::{BufWriter, Write};
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.scratchpad_path)?;
        let mut writer = BufWriter::new(file);
        writer.write_all(content.as_bytes())?;
        writer.flush()
    }
}
