use codex_manager_cli::app_state::{create_app_state, AppOptions};
use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionStatus,
};
use codex_manager_cli::ui::render_state_to_text;

#[test]
fn main_view_renders_manager_projects_sessions_and_queue() {
    // Main画面は横断監視の入口なので、主要な状態が一画面に揃っていることを確認する。
    let state = create_app_state(
        vec![snapshot("api", SessionStatus::Failed)],
        AppOptions {
            suggestions_enabled: true,
        },
    );
    let rendered = render_state_to_text(&state, 120, 32).expect("main view can be drawn");

    assert!(rendered.contains("Manager Codex"));
    assert!(rendered.contains("Main"));
    assert!(rendered.contains("api"));
    assert!(rendered.contains("running tests"));
    assert!(rendered.contains("横断キュー"));
    assert!(rendered.contains("failed"));
}

fn snapshot(project: &str, status: SessionStatus) -> codex_manager_cli::session::SessionSnapshot {
    create_session_snapshot(SessionInput {
        project_path: Some(format!("/repo/{project}")),
        thread_id: Some(format!("thread-{project}")),
        pid: Some(42),
        tty: Some("ttys042".into()),
        backend: BackendKind::ExternalTty,
        status,
        latest_lines: vec!["checking files".into(), "running tests".into()],
        pending_action: None,
        last_updated: Some("2026-06-18T12:00:00Z".into()),
    })
}
