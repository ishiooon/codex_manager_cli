use codex_manager_cli::codex_history::{parse_history_text, read_history_dir};
use codex_manager_cli::session::SessionStatus;
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn history_text_becomes_snapshot_with_latest_two_lines() {
    // Codex履歴の行を読み、画面で扱うセッション状態へ正規化する。
    let snapshots = parse_history_text(
        r#"
{"type":"session","thread_id":"thread-api","project_path":"/repo/api","timestamp":"2026-06-19T12:00:00Z"}
{"type":"agent_message","message":"checking files","timestamp":"2026-06-19T12:01:00Z"}
{"type":"agent_message","message":"running tests","timestamp":"2026-06-19T12:02:00Z"}
{"type":"agent_message","message":"tests passed","timestamp":"2026-06-19T12:03:00Z"}
{"type":"turn_completed","status":"completed","timestamp":"2026-06-19T12:04:00Z"}
"#,
        None,
    );

    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].thread_id.as_deref(), Some("thread-api"));
    assert_eq!(snapshots[0].project_name, "api");
    assert_eq!(snapshots[0].status, SessionStatus::Completed);
    assert_eq!(
        snapshots[0].latest_lines,
        vec!["running tests".to_string(), "tests passed".to_string()]
    );
    assert_eq!(
        snapshots[0].last_updated.as_deref(),
        Some("2026-06-19T12:04:00Z")
    );
}

#[test]
fn approval_request_in_history_marks_waiting_approval() {
    // 承認要求は右キューに上げられるよう、保留アクションとして保持する。
    let snapshots = parse_history_text(
        r#"
{"type":"session","thread_id":"thread-api","project_path":"/repo/api"}
{"type":"approval_request","action":"yes_no_approval","message":"Allow command?","timestamp":"2026-06-19T12:01:00Z"}
"#,
        None,
    );

    assert_eq!(snapshots[0].status, SessionStatus::WaitingApproval);
    assert_eq!(
        snapshots[0].pending_action.as_deref(),
        Some("yes_no_approval")
    );
    assert_eq!(
        snapshots[0].latest_lines,
        vec!["Allow command?".to_string()]
    );
}

#[test]
fn history_reader_uses_only_given_directory() {
    // 履歴読み取りは呼び出し側が渡したディレクトリだけを対象にする。
    let dir = unique_temp_dir("history");
    fs::write(
        dir.join("session.jsonl"),
        r#"{"thread_id":"thread-web","project_path":"/repo/web","type":"turn_failed","message":"failed","timestamp":"2026-06-19T12:00:00Z"}"#,
    )
    .expect("fixture can be written");

    let snapshots = read_history_dir(&dir).expect("history can be read");

    assert_eq!(snapshots.len(), 1);
    assert_eq!(snapshots[0].project_name, "web");
    assert_eq!(snapshots[0].status, SessionStatus::Failed);
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "codex-manager-history-{label}-{}",
        std::process::id()
    ));
    reset_dir(&path);
    path
}

fn reset_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("old temp dir can be removed");
    }
    fs::create_dir_all(path).expect("temp dir can be created");
}
