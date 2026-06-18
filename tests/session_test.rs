use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionStatus,
};

#[test]
fn running_codex_process_becomes_main_snapshot() {
    // 実行中の外部TTYセッションを、Main画面で扱う統一状態へ正規化する。
    let snapshot = create_session_snapshot(SessionInput {
        project_path: Some("/repo/app".into()),
        thread_id: Some("thread-1".into()),
        pid: Some(123),
        tty: Some("ttys001".into()),
        backend: BackendKind::ExternalTty,
        status: SessionStatus::Running,
        latest_lines: vec!["checking files".into(), "running tests".into()],
        pending_action: None,
        last_updated: Some("2026-06-18T12:00:00Z".into()),
    });

    assert_eq!(snapshot.project_name, "app");
    assert_eq!(snapshot.status, SessionStatus::Running);
    assert_eq!(
        snapshot.latest_lines,
        vec!["checking files".to_string(), "running tests".to_string()]
    );
}

#[test]
fn unknown_project_uses_safe_name_and_keeps_latest_two_lines() {
    // パス情報が不足していても、画面表示に使える安全な名前へ落とす。
    let snapshot = create_session_snapshot(SessionInput {
        project_path: None,
        thread_id: None,
        pid: None,
        tty: None,
        backend: BackendKind::HistoryOnly,
        status: SessionStatus::Idle,
        latest_lines: vec!["one".into(), "two".into(), "three".into()],
        pending_action: None,
        last_updated: None,
    });

    assert_eq!(snapshot.project_name, "Unknown");
    assert_eq!(
        snapshot.latest_lines,
        vec!["two".to_string(), "three".to_string()]
    );
}

#[test]
fn unknown_status_label_falls_back_to_idle() {
    // 状態DBや外部プロセス由来の未知の値で、TUI全体を落とさないようにする。
    assert_eq!(
        SessionStatus::from_label("waiting_approval"),
        SessionStatus::WaitingApproval
    );
    assert_eq!(
        SessionStatus::from_label("unexpected_state"),
        SessionStatus::Idle
    );
}
