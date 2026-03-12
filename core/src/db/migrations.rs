//! Database Migrations
//! 
//! Database migration management.

use crate::db::{Database, DbError};

/// Run all migrations
pub fn run_migrations(db: &Database) -> Result<(), DbError> {
    db.migrate()?;
    Ok(())
}
