use codex_manager_cli::app_state::{
    create_app_state, select_project_by_index, select_queue_by_index, show_action_preview,
    show_help, show_settings, AppOptions,
};
use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionStatus,
};
use codex_manager_cli::settings::default_settings;
use codex_manager_cli::ui::render_state_to_text;

#[test]
fn main_view_renders_manager_projects_sessions_and_queue() {
    // Main画面は横断監視の入口なので、主要な状態が一画面に揃っていることを確認する。
    let state = create_app_state(
        vec![snapshot("api", SessionStatus::Failed)],
        AppOptions {
            suggestions_enabled: true,
        },
    );
    let rendered = render_state_to_text(&state, 120, 32).expect("main view can be drawn");

    assert!(rendered.contains("Manager Codex"));
    assert!(rendered.contains("Main"));
    assert!(rendered.contains("api"));
    assert!(rendered.contains("running tests"));
    assert!(rendered.contains("横断キュー"));
    assert!(rendered.contains("failed"));
}

#[test]
fn selected_project_is_visible_in_project_list_and_main_panel() {
    // 選択中のプロジェクトは、一覧と中央画面の両方で判別できるようにする。
    let state = create_app_state(
        vec![snapshot("api", SessionStatus::Running)],
        AppOptions {
            suggestions_enabled: false,
        },
    );
    let selected = select_project_by_index(state, 1);

    let rendered = render_state_to_text(&selected, 120, 32).expect("selected view can be drawn");

    assert!(rendered.contains("> api"));
    assert!(rendered.contains("Selected: api"));
}

#[test]
fn project_detail_renders_only_selected_project_sessions() {
    // Project Detailでは、選択したプロジェクトの状態だけを読みやすく表示する。
    let state = create_app_state(
        vec![
            snapshot_with_line("api", SessionStatus::Running, "api is running"),
            snapshot_with_line("web", SessionStatus::Running, "web is running"),
        ],
        AppOptions {
            suggestions_enabled: false,
        },
    );
    let selected = select_project_by_index(state, 1);

    let rendered = render_state_to_text(&selected, 120, 32).expect("project detail can be drawn");

    assert!(rendered.contains("Project Detail: api"));
    assert!(rendered.contains("api is running"));
    assert!(!rendered.contains("web is running"));
}

#[test]
fn selected_queue_item_and_reprompt_draft_are_visible() {
    // 右キューで選んだ項目は、一覧の印と中央画面の下書きで確認できるようにする。
    let state = create_app_state(
        vec![snapshot_with_line(
            "api",
            SessionStatus::Failed,
            "tests failed",
        )],
        AppOptions {
            suggestions_enabled: true,
        },
    );
    let selected = select_queue_by_index(state, 0);

    let rendered = render_state_to_text(&selected, 120, 32).expect("queue draft can be drawn");

    assert!(rendered.contains("> failed api"));
    assert!(rendered.contains("Reprompt Draft"));
    assert!(rendered.contains("失敗原因"));
}

#[test]
fn settings_view_renders_current_safety_configuration() {
    // 設定画面では、保存先や提案機能の状態を一目で確認できるようにする。
    let state = create_app_state(
        Vec::new(),
        AppOptions {
            suggestions_enabled: true,
        },
    );
    let settings = default_settings();
    let state = show_settings(state, &settings);

    let rendered = render_state_to_text(&state, 120, 32).expect("settings view can be drawn");

    assert!(rendered.contains("Settings"));
    assert!(rendered.contains("storage_root: .codex-manager"));
    assert!(rendered.contains("suggestions: true"));
}

#[test]
fn help_view_renders_key_bindings() {
    // ヘルプ画面では、主要操作のキーをTUI内で確認できるようにする。
    let state = show_help(create_app_state(
        Vec::new(),
        AppOptions {
            suggestions_enabled: true,
        },
    ));

    let rendered = render_state_to_text(&state, 120, 32).expect("help view can be drawn");

    assert!(rendered.contains("Help"));
    assert!(rendered.contains("j/k"));
    assert!(rendered.contains("Tab"));
    assert!(rendered.contains("s: settings"));
}

#[test]
fn action_preview_view_renders_confirmation_text() {
    // 外部操作の前には、中央画面で確認内容を表示する。
    let state = show_action_preview(
        create_app_state(
            Vec::new(),
            AppOptions {
                suggestions_enabled: true,
            },
        ),
        "api: Codex起動を確認してください。",
    );

    let rendered = render_state_to_text(&state, 120, 32).expect("action preview can be drawn");

    assert!(rendered.contains("Action Preview"));
    assert!(rendered.contains("Codex起動"));
}

fn snapshot(project: &str, status: SessionStatus) -> codex_manager_cli::session::SessionSnapshot {
    snapshot_with_line(project, status, "running tests")
}

fn snapshot_with_line(
    project: &str,
    status: SessionStatus,
    line: &str,
) -> codex_manager_cli::session::SessionSnapshot {
    create_session_snapshot(SessionInput {
        project_path: Some(format!("/repo/{project}")),
        thread_id: Some(format!("thread-{project}")),
        pid: Some(42),
        tty: Some("ttys042".into()),
        backend: BackendKind::ExternalTty,
        status,
        latest_lines: vec!["checking files".into(), line.into()],
        pending_action: None,
        last_updated: Some("2026-06-18T12:00:00Z".into()),
    })
}
