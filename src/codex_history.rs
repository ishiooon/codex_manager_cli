use crate::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionSnapshot, SessionStatus,
};
use std::{fs, path::Path};

#[derive(Clone, Debug, Eq, PartialEq)]
struct HistoryDraft {
    project_path: Option<String>,
    thread_id: Option<String>,
    status: SessionStatus,
    latest_lines: Vec<String>,
    pending_action: Option<String>,
    last_updated: Option<String>,
}

pub fn parse_history_text(text: &str, fallback_project_path: Option<&str>) -> Vec<SessionSnapshot> {
    let mut draft = HistoryDraft::new(fallback_project_path);
    let mut seen = false;

    for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        seen = true;
        apply_history_line(line, &mut draft);
    }

    if seen {
        vec![draft.into_snapshot()]
    } else {
        Vec::new()
    }
}

pub fn read_history_dir(dir: &Path) -> std::io::Result<Vec<SessionSnapshot>> {
    // 呼び出し側が渡した履歴ディレクトリだけを読み、実ユーザーの設定には触れない。
    let mut files = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    files.sort_by_key(|entry| entry.path());

    let mut snapshots = Vec::new();
    for entry in files {
        if entry.file_type()?.is_file() {
            snapshots.extend(parse_history_text(&fs::read_to_string(entry.path())?, None));
        }
    }

    Ok(snapshots)
}

impl HistoryDraft {
    fn new(fallback_project_path: Option<&str>) -> Self {
        Self {
            project_path: fallback_project_path.map(str::to_string),
            thread_id: None,
            status: SessionStatus::Idle,
            latest_lines: Vec::new(),
            pending_action: None,
            last_updated: None,
        }
    }

    fn into_snapshot(self) -> SessionSnapshot {
        create_session_snapshot(SessionInput {
            project_path: self.project_path,
            thread_id: self.thread_id,
            pid: None,
            tty: None,
            backend: BackendKind::HistoryOnly,
            status: self.status,
            latest_lines: self.latest_lines,
            pending_action: self.pending_action,
            last_updated: self.last_updated,
        })
    }
}

fn apply_history_line(line: &str, draft: &mut HistoryDraft) {
    update_identity(line, draft);
    update_timestamp(line, draft);
    update_message(line, draft);
    update_status(line, draft);
}

fn update_identity(line: &str, draft: &mut HistoryDraft) {
    if draft.thread_id.is_none() {
        draft.thread_id = json_string_value(line, "thread_id");
    }
    if draft.project_path.is_none() {
        draft.project_path = json_string_value(line, "project_path");
    }
}

fn update_timestamp(line: &str, draft: &mut HistoryDraft) {
    if let Some(timestamp) = json_string_value(line, "timestamp") {
        draft.last_updated = Some(timestamp);
    }
}

fn update_message(line: &str, draft: &mut HistoryDraft) {
    if let Some(message) = json_string_value(line, "message") {
        draft.latest_lines.push(message);
    }
}

fn update_status(line: &str, draft: &mut HistoryDraft) {
    let event_type = json_string_value(line, "type").unwrap_or_default();
    let status = json_string_value(line, "status").unwrap_or_default();

    if event_type.contains("approval_request") {
        draft.status = SessionStatus::WaitingApproval;
        draft.pending_action = json_string_value(line, "action");
    } else if event_type.contains("input_request") {
        draft.status = SessionStatus::WaitingInput;
    } else if event_type.contains("turn_failed") || status == "failed" {
        draft.status = SessionStatus::Failed;
    } else if event_type.contains("turn_completed") || status == "completed" {
        draft.status = SessionStatus::Completed;
    } else if draft.status == SessionStatus::Idle {
        draft.status = SessionStatus::Running;
    }
}

fn json_string_value(line: &str, key: &str) -> Option<String> {
    let key_pattern = format!("\"{key}\"");
    let start = line.find(&key_pattern)? + key_pattern.len();
    let after_colon = line[start..].find(':')? + start + 1;
    let value = line[after_colon..].trim_start();
    let value = value.strip_prefix('"')?;
    let end = value.find('"')?;

    Some(value[..end].to_string())
}
