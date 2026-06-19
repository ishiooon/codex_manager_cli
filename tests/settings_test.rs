use codex_manager_cli::settings::{
    default_settings, parse_settings, render_settings, BackendPreference, OperationMode,
};

#[test]
fn default_settings_use_semi_auto_with_suggestions_enabled() {
    // 初期状態は安全側の半自動で、おすすめプロンプトは表示できるようにする。
    let settings = default_settings();

    assert_eq!(settings.global_mode, OperationMode::SemiAuto);
    assert!(settings.suggestions_enabled);
    assert!(settings.conversation_logging_enabled);
    assert_eq!(settings.backend_preference, BackendPreference::HistoryOnly);
}

#[test]
fn settings_can_be_rendered_for_future_config_file() {
    // 実ファイル書き込み前に、保存内容を純粋関数として確認できるようにする。
    let settings = default_settings();
    let rendered = render_settings(&settings);

    assert!(rendered.contains("global_mode = \"semi_auto\""));
    assert!(rendered.contains("suggestions_enabled = true"));
    assert!(rendered.contains("conversation_logging_enabled = true"));
    assert!(rendered.contains("backend_preference = \"history_only\""));
    assert!(rendered.contains("storage_root = \".codex-manager\""));
}

#[test]
fn settings_can_be_parsed_from_rendered_text() {
    // 設定ファイルを読み直しても、運用モードや信頼済みパスが再現される。
    let parsed = parse_settings(
        r#"
global_mode = "auto_assist"
suggestions_enabled = false
conversation_logging_enabled = false
backend_preference = "managed_pty"
storage_root = "/tmp/codex-manager"
trusted_project_paths = ["/repo/api", "/repo/web"]
"#,
    );

    assert_eq!(parsed.global_mode, OperationMode::AutoAssist);
    assert!(!parsed.suggestions_enabled);
    assert!(!parsed.conversation_logging_enabled);
    assert_eq!(parsed.backend_preference, BackendPreference::ManagedPty);
    assert_eq!(parsed.storage_root, "/tmp/codex-manager");
    assert_eq!(
        parsed.trusted_project_paths,
        vec!["/repo/api".to_string(), "/repo/web".to_string()]
    );
}
