use codex_manager_cli::editor::{build_editor_command, EditorLaunchRequest};

#[test]
fn editor_command_prefers_editor_environment_value() {
    // EDITORに引数が含まれる場合も、シェルを使わず配列へ分ける。
    let plan = build_editor_command(EditorLaunchRequest {
        project_path: "/repo/api".into(),
        trusted_project_paths: vec!["/repo/api".into()],
        editor_env: Some("code --wait".into()),
    })
    .expect("editor command can be built");

    assert_eq!(plan.program, "code");
    assert_eq!(plan.args, vec!["--wait", "."]);
    assert_eq!(plan.current_dir.as_deref(), Some("/repo/api"));
}

#[test]
fn editor_command_falls_back_to_nvim() {
    // EDITORが未設定なら、ユーザー要望に合わせてnvimを使う。
    let plan = build_editor_command(EditorLaunchRequest {
        project_path: "/repo/api".into(),
        trusted_project_paths: vec!["/repo/api".into()],
        editor_env: None,
    })
    .expect("editor command can be built");

    assert_eq!(plan.program, "nvim");
    assert_eq!(plan.args, vec!["."]);
}

#[test]
fn editor_command_rejects_untrusted_project() {
    // 未信頼のパスでは外部エディタを開かない。
    let error = build_editor_command(EditorLaunchRequest {
        project_path: "/repo/api".into(),
        trusted_project_paths: vec!["/repo/web".into()],
        editor_env: None,
    })
    .expect_err("untrusted project is rejected");

    assert!(error.contains("信頼済み"));
}
