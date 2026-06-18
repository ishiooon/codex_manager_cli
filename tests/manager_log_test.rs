use codex_manager_cli::manager_log::{render_manager_log_event, ManagerLogEvent};

#[test]
fn manager_log_event_renders_jsonl_like_line() {
    // 管理ログは後で追跡しやすいよう、1イベント1行の形式にする。
    let line = render_manager_log_event(ManagerLogEvent {
        occurred_at: "2026-06-19T12:00:00Z".into(),
        kind: "state_summary".into(),
        project_name: Some("api".into()),
        summary: "queue=2 sessions=3".into(),
    });

    assert!(line.contains("\"kind\":\"state_summary\""));
    assert!(line.contains("\"project\":\"api\""));
    assert!(line.ends_with('\n'));
}

#[test]
fn manager_log_redacts_secret_like_values() {
    // 認証情報らしい値はログへそのまま残さない。
    let line = render_manager_log_event(ManagerLogEvent {
        occurred_at: "2026-06-19T12:00:00Z".into(),
        kind: "state_summary".into(),
        project_name: None,
        summary: "token=abc password=secret normal".into(),
    });

    assert!(!line.contains("abc"));
    assert!(!line.contains("secret"));
    assert!(line.contains("normal"));
    assert!(line.contains("[redacted]"));
}
