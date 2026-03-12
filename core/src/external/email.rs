//! Email Integration
//! 
//! Provides IMAP/SMTP email integration with whitelisting.

use serde::{Deserialize, Serialize};

/// Email message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailMessage {
    pub from: String,
    pub to: String,
    pub subject: String,
    pub body: String,
    pub date: String,
}

/// Email whitelist entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailWhitelistEntry {
    pub email: String,
    pub allowed_at: String,
}

/// Email config
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailConfig {
    pub imap_host: String,
    pub imap_port: u16,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: String,
    pub allowed_senders: Vec<String>,
}

impl EmailConfig {
    pub fn is_allowed(&self, sender: &str) -> bool {
        self.allowed_senders.contains(&sender.to_lowercase())
    }
}
