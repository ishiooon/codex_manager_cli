use std::process::Command;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[test]
fn once_mode_prints_main_screen_and_exits() {
    // CIやnpm経由でも確認しやすいように、一回描画して終了する入口を用意する。
    let output = Command::new(env!("CARGO_BIN_EXE_codex-manager-cli"))
        .args(["--once", "--no-color", "--env=localdev"])
        .output()
        .expect("codex-manager-cli binary can run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains("Manager Codex"));
    assert!(stdout.contains("横断キュー"));
}

#[test]
fn env_option_rejects_non_localdev_even_when_localdev_is_present() {
    // 複数の環境指定が混ざった場合でも、localdev以外は明確に拒否する。
    let output = Command::new(env!("CARGO_BIN_EXE_codex-manager-cli"))
        .args(["--once", "--no-color", "--env=localdev", "--env=staging"])
        .output()
        .expect("codex-manager-cli binary can run");
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success());
    assert!(stderr.contains("only --env=localdev is supported"));
}

#[test]
fn interactive_mode_without_once_reaches_terminal_requirement() {
    // 自動テストは対話端末を持たないため、通常起動は端末要件のエラーまで進む。
    let output = Command::new(env!("CARGO_BIN_EXE_codex-manager-cli"))
        .args(["--no-color", "--env=localdev"])
        .output()
        .expect("codex-manager-cli binary can run");
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(!output.status.success());
    assert!(stderr.contains("interactive mode requires a terminal"));
    assert!(!stderr.contains("--once is required until interactive mode is implemented"));
}

#[test]
fn once_mode_reads_explicit_history_dir_without_initializing_storage() {
    // 一回描画は明示された履歴だけを読み、保存初期化は勝手に行わない。
    let base = unique_temp_dir("once-history");
    let history_dir = base.join("history");
    fs::create_dir_all(&history_dir).expect("history dir can be created");
    fs::write(
        history_dir.join("session.jsonl"),
        r#"{"thread_id":"thread-api","project_path":"/repo/api","type":"turn_failed","message":"tests failed","timestamp":"2026-06-19T12:00:00Z"}"#,
    )
    .expect("history fixture can be written");

    let output = Command::new(env!("CARGO_BIN_EXE_codex-manager-cli"))
        .args([
            "--once",
            "--no-color",
            "--env=localdev",
            &format!("--data-dir={}", base.display()),
            &format!("--history-dir={}", history_dir.display()),
        ])
        .output()
        .expect("codex-manager-cli binary can run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    assert!(output.status.success());
    assert!(stdout.contains("api"));
    assert!(stdout.contains("failed"));
    assert!(!base.join(".codex-manager").exists());
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("codex-manager-cli-{label}-{}", std::process::id()));
    reset_dir(&path);
    path
}

fn reset_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("old temp dir can be removed");
    }
    fs::create_dir_all(path).expect("temp dir can be created");
}
