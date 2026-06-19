use codex_manager_cli::cli_options::parse_cli_options;

#[test]
fn once_mode_options_are_accepted() {
    // 一回描画の入口は、継続的インテグレーションでも安定して確認できる契約として残す。
    let options = parse_cli_options(&args(["--once", "--no-color", "--env=localdev"]))
        .expect("once mode options should be accepted");

    assert!(options.once);
    assert!(options.no_color);
}

#[test]
fn interactive_mode_without_once_is_accepted() {
    // 対話TUIは通常起動の入口なので、--once がなくてもエラーにしない。
    let options = parse_cli_options(&args(["--no-color", "--env=localdev"]))
        .expect("interactive mode should be accepted");

    assert!(!options.once);
    assert!(options.no_color);
}

#[test]
fn explicit_local_paths_are_accepted() {
    // 自動テストや検証では、実ユーザーの設定ではなく明示パスを渡せるようにする。
    let options = parse_cli_options(&args([
        "--once",
        "--env=localdev",
        "--data-dir=/tmp/codex-manager",
        "--history-dir=/tmp/codex-history",
        "--settings=/tmp/codex-settings.toml",
    ]))
    .expect("path options should be accepted");

    assert_eq!(options.data_dir.as_deref(), Some("/tmp/codex-manager"));
    assert_eq!(options.history_dir.as_deref(), Some("/tmp/codex-history"));
    assert_eq!(
        options.settings_path.as_deref(),
        Some("/tmp/codex-settings.toml")
    );
}

#[test]
fn env_option_rejects_non_localdev() {
    // ローカル開発以外の環境指定は、意図しない実行先を避けるため明確に拒否する。
    let error = parse_cli_options(&args(["--once", "--env=staging"]))
        .expect_err("non localdev env should be rejected");

    assert!(error.contains("only --env=localdev is supported"));
}

fn args<const N: usize>(values: [&str; N]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}
