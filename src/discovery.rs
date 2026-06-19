use crate::{
    process_scan::{scan_codex_processes, CodexProcess},
    session::{create_session_snapshot, BackendKind, SessionInput, SessionSnapshot, SessionStatus},
    session_merge::merge_session_snapshots,
};

pub fn current_sessions() -> Vec<SessionSnapshot> {
    // OSのプロセス一覧を読み、実行中のCodex CLIだけを画面用の状態へ変換する。
    let process_sessions = scan_codex_processes()
        .unwrap_or_default()
        .into_iter()
        .map(snapshot_from_process)
        .collect();

    merge_discovered_sessions(process_sessions, Vec::new())
}

pub fn merge_discovered_sessions(
    process_sessions: Vec<SessionSnapshot>,
    history_sessions: Vec<SessionSnapshot>,
) -> Vec<SessionSnapshot> {
    merge_session_snapshots(
        process_sessions
            .into_iter()
            .chain(history_sessions)
            .collect(),
    )
}

fn snapshot_from_process(process: CodexProcess) -> SessionSnapshot {
    create_session_snapshot(SessionInput {
        project_path: process.project_path,
        thread_id: None,
        pid: Some(process.pid),
        tty: Some(process.tty),
        backend: BackendKind::ExternalTty,
        status: SessionStatus::Running,
        latest_lines: vec![process.command],
        pending_action: None,
        last_updated: None,
    })
}
