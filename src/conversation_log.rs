use crate::log_safety::{escape_json, redact_sensitive_text};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConversationRole {
    User,
    Manager,
    ProjectCodex,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConversationLogEvent {
    pub occurred_at: String,
    pub role: ConversationRole,
    pub project_name: Option<String>,
    pub message: String,
}

pub fn render_conversation_log_event(event: ConversationLogEvent) -> String {
    format!(
        "{{\"at\":\"{}\",\"role\":\"{}\",\"project\":{},\"message\":\"{}\"}}\n",
        escape_json(&event.occurred_at),
        event.role.label(),
        render_project_name(event.project_name.as_deref()),
        escape_json(&redact_sensitive_text(&event.message))
    )
}

impl ConversationRole {
    pub fn label(&self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Manager => "manager",
            Self::ProjectCodex => "project_codex",
        }
    }
}

fn render_project_name(project_name: Option<&str>) -> String {
    project_name
        .map(|name| format!("\"{}\"", escape_json(name)))
        .unwrap_or_else(|| "null".to_string())
}
