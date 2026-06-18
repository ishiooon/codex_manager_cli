use codex_manager_cli::queue::{create_queue_items, QueueKind, QueueOptions};
use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionSnapshot, SessionStatus,
};

#[test]
fn approval_wait_becomes_urgent_without_unneeded_suggestion() {
    // yes/noだけの単純な承認は、右キューで目立たせるが追加プロンプトは作らない。
    let snapshot = snapshot(
        "api",
        SessionStatus::WaitingApproval,
        Some("yes_no_approval"),
    );

    let items = create_queue_items(
        &[snapshot],
        QueueOptions {
            suggestions_enabled: true,
        },
    );

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, QueueKind::Approval);
    assert!(items[0].urgent);
    assert!(items[0].suggested_prompt.is_none());
}

#[test]
fn completed_and_failed_items_can_be_reprompted_in_time_order() {
    // 完了と失敗は時間順を守りつつ、再プロンプト導線を持つ。
    let older = snapshot_at("web", SessionStatus::Completed, "2026-06-18T12:00:00Z");
    let newer = snapshot_at("worker", SessionStatus::Failed, "2026-06-18T12:01:00Z");

    let items = create_queue_items(
        &[newer, older],
        QueueOptions {
            suggestions_enabled: true,
        },
    );

    assert_eq!(items[0].project_name, "web");
    assert_eq!(items[0].kind, QueueKind::Completed);
    assert!(items[0].can_reprompt);
    assert!(items[0].suggested_prompt.is_some());
    assert_eq!(items[1].project_name, "worker");
    assert_eq!(items[1].kind, QueueKind::Failed);
    assert!(items[1].can_reprompt);
}

#[test]
fn queue_items_without_timestamp_are_sorted_last() {
    // 時刻不明のイベントは、既知の時刻を持つイベントの後ろに置く。
    let mut unknown_time = snapshot("unknown", SessionStatus::Failed, None);
    unknown_time.last_updated = None;
    let known_time = snapshot_at("known", SessionStatus::Completed, "2026-06-18T12:00:00Z");

    let items = create_queue_items(
        &[unknown_time, known_time],
        QueueOptions {
            suggestions_enabled: true,
        },
    );

    assert_eq!(items[0].project_name, "known");
    assert_eq!(items[1].project_name, "unknown");
}

fn snapshot(project: &str, status: SessionStatus, pending_action: Option<&str>) -> SessionSnapshot {
    create_session_snapshot(SessionInput {
        project_path: Some(format!("/repo/{project}")),
        thread_id: Some(format!("thread-{project}")),
        pid: Some(100),
        tty: Some("ttys001".into()),
        backend: BackendKind::AppServer,
        status,
        latest_lines: vec!["latest".into()],
        pending_action: pending_action.map(str::to_string),
        last_updated: Some("2026-06-18T12:00:00Z".into()),
    })
}

fn snapshot_at(project: &str, status: SessionStatus, last_updated: &str) -> SessionSnapshot {
    let mut snapshot = snapshot(project, status, None);
    snapshot.last_updated = Some(last_updated.to_string());
    snapshot
}
