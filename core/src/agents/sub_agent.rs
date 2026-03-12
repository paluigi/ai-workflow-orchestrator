//! Sub-Agent
//! 
//! Defines sub-agent structures (placeholder for Phase 5).

/// Sub-agent definition
pub struct SubAgent {
    pub id: String,
    pub name: String,
    pub system_prompt: String,
    pub tool_permissions: Vec<String>,
}

impl SubAgent {
    pub fn new(name: impl Into<String>, system_prompt: impl Into<String>) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            system_prompt: system_prompt.into(),
            tool_permissions: Vec::new(),
        }
    }
}
