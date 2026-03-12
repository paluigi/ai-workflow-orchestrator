//! Telegram Integration
//! 
//! Provides Telegram bot API integration with whitelisting.

use serde::{Deserialize, Serialize};

/// Telegram message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramMessage {
    pub chat_id: i64,
    pub username: Option<String>,
    pub text: String,
    pub message_id: i64,
}

/// Telegram whitelist entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramWhitelistEntry {
    pub chat_id: i64,
    pub username: Option<String>,
    pub allowed_at: String,
}

/// Telegram config
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    pub bot_token: String,
    pub allowed_chats: Vec<i64>,
}

impl TelegramConfig {
    pub fn is_allowed(&self, chat_id: i64) -> bool {
        self.allowed_chats.contains(&chat_id)
    }
}
