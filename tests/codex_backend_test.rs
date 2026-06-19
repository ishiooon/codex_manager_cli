use codex_manager_cli::codex_backend::{
    build_codex_command, CodexLaunchMode, CodexPrompt, CodexTransport,
};

#[test]
fn interactive_codex_command_uses_cd_argument_array() {
    // シェル文字列ではなく、引数配列で対象プロジェクトを渡す。
    let plan = build_codex_command("/repo/api", CodexLaunchMode::Interactive)
        .expect("interactive command can be built");

    assert_eq!(plan.program, "codex");
    assert_eq!(plan.args, vec!["--cd", "/repo/api"]);
    assert_eq!(plan.current_dir.as_deref(), Some("/repo/api"));
}

#[test]
fn exec_codex_command_keeps_prompt_as_single_argument() {
    // プロンプト本文は分割せず、codex execへ一つの引数として渡す。
    let plan = build_codex_command(
        "/repo/api",
        CodexLaunchMode::Exec(CodexPrompt::new("次の作業へ進んでください")),
    )
    .expect("exec command can be built");

    assert_eq!(
        plan.args,
        vec!["--cd", "/repo/api", "exec", "次の作業へ進んでください"]
    );
}

#[test]
fn app_server_backend_is_explicitly_experimental() {
    // app-serverは実験的なため、利用者が明示的に選ぶバックエンドとして扱う。
    let plan = CodexTransport::AppServer.command_plan();

    assert_eq!(plan.program, "codex");
    assert_eq!(plan.args, vec!["app-server", "--transport", "stdio"]);
}
