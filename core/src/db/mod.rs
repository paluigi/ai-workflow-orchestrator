//! Database Layer
//! 
//! SQLite with sqlite-vec for vector storage.

pub mod schema;
pub mod migrations;

use async_trait::async_trait;
use rusqlite::Connection;
use thiserror::Error;

/// Database error
#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    
    #[error("Database not initialized")]
    NotInitialized,
    
    #[error("Migration error: {0}")]
    Migration(String),
}

impl serde::Serialize for DbError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

/// Database connection manager
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open a database file
    pub fn open(path: &str) -> Result<Self, DbError> {
        let conn = Connection::open(path)?;
        Ok(Self { conn })
    }
    
    /// Get the connection
    pub fn connection(&self) -> &Connection {
        &self.conn
    }
    
    /// Run migrations
    pub fn migrate(&self) -> Result<(), DbError> {
        // Will be implemented in Phase 2
        Ok(())
    }
}

/// Inference Engine trait - implemented by AI providers
#[async_trait]
pub trait InferenceEngine: Send + Sync {
    async fn infer(&self, request: super::ai::InferenceRequest) 
        -> Result<super::ai::InferenceResponse, super::ai::InferenceError>;
    
    fn provider_name(&self) -> &str;
}
