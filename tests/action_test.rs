use codex_manager_cli::action::{plan_action, ActionKind, ActionRequest, ConfirmationLevel};
use codex_manager_cli::settings::default_settings;

#[test]
fn reprompt_action_requires_confirmation_for_trusted_project() {
    // 再プロンプトは送信前に内容確認を挟む。
    let settings = settings_with_trust("/repo/api");
    let plan = plan_action(
        ActionRequest::new("api", Some("/repo/api"), ActionKind::Reprompt)
            .with_prompt("失敗原因を要約してください。"),
        &settings,
    );

    assert_eq!(plan.confirmation, ConfirmationLevel::Confirm);
    assert!(plan.summary.contains("api"));
    assert!(plan.detail.contains("失敗原因"));
}

#[test]
fn launch_action_is_blocked_for_untrusted_project() {
    // 未信頼のプロジェクトでは、Codex起動や送信に進ませない。
    let settings = settings_with_trust("/repo/web");
    let plan = plan_action(
        ActionRequest::new("api", Some("/repo/api"), ActionKind::LaunchCodex),
        &settings,
    );

    assert_eq!(plan.confirmation, ConfirmationLevel::Blocked);
    assert!(plan.detail.contains("信頼済み"));
}

#[test]
fn simple_approval_action_explains_without_auto_approval() {
    // yes/no承認待ちは、自動承認ではなく影響説明の確認だけを作る。
    let settings = settings_with_trust("/repo/api");
    let plan = plan_action(
        ActionRequest::new("api", Some("/repo/api"), ActionKind::ExplainApproval)
            .with_pending_action("yes_no_approval"),
        &settings,
    );

    assert_eq!(plan.confirmation, ConfirmationLevel::Confirm);
    assert!(plan.detail.contains("自動承認しません"));
}

fn settings_with_trust(path: &str) -> codex_manager_cli::settings::ManagerSettings {
    let mut settings = default_settings();
    settings.trusted_project_paths = vec![path.to_string()];
    settings
}
