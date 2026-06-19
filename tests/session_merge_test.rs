use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionSnapshot, SessionStatus,
};
use codex_manager_cli::session_merge::merge_session_snapshots;

#[test]
fn merge_prefers_running_process_over_history_for_same_thread() {
    // 同じスレッドの履歴と実行中プロセスが重なった場合、現在動いている情報を優先する。
    let history = snapshot(
        "api",
        BackendKind::HistoryOnly,
        SessionStatus::Completed,
        None,
    );
    let process = snapshot(
        "api",
        BackendKind::ExternalTty,
        SessionStatus::Running,
        Some(4242),
    );

    let merged = merge_session_snapshots(vec![history, process]);

    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].status, SessionStatus::Running);
    assert_eq!(merged[0].pid, Some(4242));
    assert_eq!(merged[0].backend, BackendKind::ExternalTty);
}

#[test]
fn merge_keeps_distinct_projects_in_stable_name_order() {
    // 統合後の一覧は、描画やテストで揺れないようプロジェクト名で安定化する。
    let merged = merge_session_snapshots(vec![
        snapshot("web", BackendKind::HistoryOnly, SessionStatus::Failed, None),
        snapshot(
            "api",
            BackendKind::HistoryOnly,
            SessionStatus::Completed,
            None,
        ),
    ]);

    assert_eq!(merged[0].project_name, "api");
    assert_eq!(merged[1].project_name, "web");
}

#[test]
fn merge_preserves_pending_action_from_history_when_process_is_running() {
    // 実行中プロセスだけでは分からない承認待ち情報は、履歴側から補完する。
    let mut history = snapshot(
        "api",
        BackendKind::HistoryOnly,
        SessionStatus::WaitingApproval,
        None,
    );
    history.pending_action = Some("yes_no_approval".into());
    let process = snapshot(
        "api",
        BackendKind::ExternalTty,
        SessionStatus::Running,
        Some(4242),
    );

    let merged = merge_session_snapshots(vec![history, process]);

    assert_eq!(merged[0].pending_action.as_deref(), Some("yes_no_approval"));
}

fn snapshot(
    project: &str,
    backend: BackendKind,
    status: SessionStatus,
    pid: Option<u32>,
) -> SessionSnapshot {
    create_session_snapshot(SessionInput {
        project_path: Some(format!("/repo/{project}")),
        thread_id: Some(format!("thread-{project}")),
        pid,
        tty: pid.map(|_| "ttys001".to_string()),
        backend,
        status,
        latest_lines: vec![format!("{project} latest")],
        pending_action: None,
        last_updated: Some("2026-06-19T12:00:00Z".into()),
    })
}
