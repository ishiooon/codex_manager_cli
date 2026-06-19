use crate::log_safety::{escape_json, redact_sensitive_text};

/// 管理Codex相当の判断や状態要約を、後から追跡するための1イベントとして持つ。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManagerLogEvent {
    pub occurred_at: String,
    pub kind: String,
    pub project_name: Option<String>,
    pub summary: String,
}

pub fn render_manager_log_event(event: ManagerLogEvent) -> String {
    format!(
        "{{\"at\":\"{}\",\"kind\":\"{}\",\"project\":{},\"summary\":\"{}\"}}\n",
        escape_json(&event.occurred_at),
        escape_json(&event.kind),
        render_project_name(event.project_name.as_deref()),
        escape_json(&redact_sensitive_text(&event.summary))
    )
}

fn render_project_name(project_name: Option<&str>) -> String {
    project_name
        .map(|name| format!("\"{}\"", escape_json(name)))
        .unwrap_or_else(|| "null".to_string())
}
