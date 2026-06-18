use codex_manager_cli::process_scan::parse_codex_processes;

#[test]
fn ps_output_returns_only_codex_cli_processes() {
    // macOS/Linuxで取得したps出力を想定し、Codex CLIだけを候補にする。
    let ps_output = "\
  101 ttys001 codex --cd /repo/app
  202 ttys002 node server.js
  303 ttys003 /usr/local/bin/codex --remote ws://127.0.0.1:9000 --cd /repo/api
  404 ttys004 codex-manager-cli --once
";

    let processes = parse_codex_processes(ps_output);

    assert_eq!(processes.len(), 2);
    assert_eq!(processes[0].pid, 101);
    assert_eq!(processes[0].tty, "ttys001");
    assert_eq!(processes[0].project_path.as_deref(), Some("/repo/app"));
    assert_eq!(processes[1].pid, 303);
    assert_eq!(processes[1].project_path.as_deref(), Some("/repo/api"));
}

#[test]
fn malformed_ps_rows_are_ignored() {
    // 権限やOS差分で壊れた行が混ざっても、検出処理全体を失敗させない。
    let ps_output = "\
not-a-pid ttys001 codex --cd /repo/app
  505 ? codex
";

    let processes = parse_codex_processes(ps_output);

    assert_eq!(processes.len(), 1);
    assert_eq!(processes[0].pid, 505);
    assert!(processes[0].project_path.is_none());
}

#[test]
fn ps_rows_accept_variable_column_spacing() {
    // psはOSやTTY幅により列間の空白数が変わるため、空白幅に依存しない。
    let ps_output = "  606   ttys006    codex --cd /repo/spaced";

    let processes = parse_codex_processes(ps_output);

    assert_eq!(processes.len(), 1);
    assert_eq!(processes[0].tty, "ttys006");
    assert_eq!(processes[0].command, "codex --cd /repo/spaced");
    assert_eq!(processes[0].project_path.as_deref(), Some("/repo/spaced"));
}
