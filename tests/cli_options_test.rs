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
fn env_option_rejects_non_localdev() {
    // ローカル開発以外の環境指定は、意図しない実行先を避けるため明確に拒否する。
    let error = parse_cli_options(&args(["--once", "--env=staging"]))
        .expect_err("non localdev env should be rejected");

    assert!(error.contains("only --env=localdev is supported"));
}

fn args<const N: usize>(values: [&str; N]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}
