use codex_manager_cli::settings::{default_settings, render_settings, OperationMode};

#[test]
fn default_settings_use_semi_auto_with_suggestions_enabled() {
    // 初期状態は安全側の半自動で、おすすめプロンプトは表示できるようにする。
    let settings = default_settings();

    assert_eq!(settings.global_mode, OperationMode::SemiAuto);
    assert!(settings.suggestions_enabled);
}

#[test]
fn settings_can_be_rendered_for_future_config_file() {
    // 実ファイル書き込み前に、保存内容を純粋関数として確認できるようにする。
    let settings = default_settings();
    let rendered = render_settings(&settings);

    assert!(rendered.contains("global_mode = \"semi_auto\""));
    assert!(rendered.contains("suggestions_enabled = true"));
}
