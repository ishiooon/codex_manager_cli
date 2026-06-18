use std::path::Path;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackendKind {
    AppServer,
    ManagedPty,
    ExternalTty,
    HistoryOnly,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SessionStatus {
    Running,
    WaitingApproval,
    WaitingInput,
    Completed,
    Failed,
    Stopped,
    Stalled,
    Idle,
}

impl SessionStatus {
    pub fn from_label(label: &str) -> Self {
        match label {
            "running" => Self::Running,
            "waiting_approval" => Self::WaitingApproval,
            "waiting_input" => Self::WaitingInput,
            "completed" => Self::Completed,
            "failed" => Self::Failed,
            "stopped" => Self::Stopped,
            "stalled" => Self::Stalled,
            "idle" => Self::Idle,
            _ => Self::Idle,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::WaitingApproval => "waiting_approval",
            Self::WaitingInput => "waiting_input",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Stalled => "stalled",
            Self::Idle => "idle",
        }
    }
}

impl BackendKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::AppServer => "app_server",
            Self::ManagedPty => "managed_pty",
            Self::ExternalTty => "external_tty",
            Self::HistoryOnly => "history_only",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionInput {
    pub project_path: Option<String>,
    pub thread_id: Option<String>,
    pub pid: Option<u32>,
    pub tty: Option<String>,
    pub backend: BackendKind,
    pub status: SessionStatus,
    pub latest_lines: Vec<String>,
    pub pending_action: Option<String>,
    pub last_updated: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SessionSnapshot {
    pub project_name: String,
    pub project_path: Option<String>,
    pub thread_id: Option<String>,
    pub pid: Option<u32>,
    pub tty: Option<String>,
    pub backend: BackendKind,
    pub status: SessionStatus,
    pub latest_lines: Vec<String>,
    pub pending_action: Option<String>,
    pub last_updated: Option<String>,
}

pub fn create_session_snapshot(input: SessionInput) -> SessionSnapshot {
    let project_name = project_name_from_path(input.project_path.as_deref());

    SessionSnapshot {
        project_name,
        project_path: input.project_path,
        thread_id: input.thread_id,
        pid: input.pid,
        tty: input.tty,
        backend: input.backend,
        status: input.status,
        latest_lines: latest_two_lines(input.latest_lines),
        pending_action: input.pending_action,
        last_updated: input.last_updated,
    }
}

fn project_name_from_path(project_path: Option<&str>) -> String {
    project_path
        .and_then(|path| Path::new(path).file_name())
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("Unknown")
        .to_string()
}

fn latest_two_lines(lines: Vec<String>) -> Vec<String> {
    let start = lines.len().saturating_sub(2);
    lines.into_iter().skip(start).collect()
}
