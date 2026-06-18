use std::process::Command;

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
