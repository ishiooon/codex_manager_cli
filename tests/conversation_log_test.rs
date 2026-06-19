use codex_manager_cli::conversation_log::{
    render_conversation_log_event, ConversationLogEvent, ConversationRole,
};

#[test]
fn conversation_log_event_renders_one_jsonl_line() {
    // ユーザーとの会話も後から時系列で追えるよう、1イベント1行にする。
    let line = render_conversation_log_event(ConversationLogEvent {
        occurred_at: "2026-06-19T12:34:00Z".into(),
        role: ConversationRole::User,
        project_name: Some("api".into()),
        message: "次に進めてください".into(),
    });

    assert!(line.contains("\"role\":\"user\""));
    assert!(line.contains("\"project\":\"api\""));
    assert!(line.contains("\"message\":\"次に進めてください\""));
    assert!(line.ends_with('\n'));
}

#[test]
fn conversation_log_redacts_sensitive_words_before_rendering() {
    // 会話ログにも認証情報らしい語を残さない。
    let line = render_conversation_log_event(ConversationLogEvent {
        occurred_at: "2026-06-19T12:34:00Z".into(),
        role: ConversationRole::Manager,
        project_name: None,
        message: "token=abc secret=value password=pass 通常文".into(),
    });

    assert!(!line.contains("abc"));
    assert!(!line.contains("value"));
    assert!(!line.contains("pass"));
    assert!(line.contains("[redacted]"));
    assert!(line.contains("通常文"));
}
