use codex_manager_cli::app_state::{
    create_app_state, reprompt_draft_for_selected_queue, select_project_by_index,
    select_queue_by_index, AppOptions,
};
use codex_manager_cli::session::{
    create_session_snapshot, BackendKind, SessionInput, SessionStatus,
};

#[test]
fn selected_project_can_be_derived_from_project_index() {
    // キー操作はインデックスだけを扱い、表示状態はプロジェクト一覧から安全に決める。
    let state = create_app_state(
        vec![snapshot("api")],
        AppOptions {
            suggestions_enabled: false,
        },
    );

    let selected = select_project_by_index(state, 1);

    assert_eq!(selected.selected_project, "api");
}

#[test]
fn selected_project_sessions_include_only_selected_project() {
    // Project Detailでは、選択中プロジェクトのセッションだけを中央画面に渡す。
    let state = create_app_state(
        vec![snapshot("api"), snapshot("web")],
        AppOptions {
            suggestions_enabled: false,
        },
    );

    let selected = select_project_by_index(state, 1);

    assert_eq!(selected.selected_project, "api");
    assert_eq!(selected.selected_project_sessions.len(), 1);
    assert_eq!(selected.selected_project_sessions[0].project_name, "api");
}

#[test]
fn main_selection_keeps_all_project_sessions_visible() {
    // Mainでは横断監視のため、すべてのセッションを中央画面に渡す。
    let state = create_app_state(
        vec![snapshot("api"), snapshot("web")],
        AppOptions {
            suggestions_enabled: false,
        },
    );

    let selected = select_project_by_index(state, 0);

    assert_eq!(selected.selected_project, "Main");
    assert_eq!(selected.selected_project_sessions.len(), 2);
}

#[test]
fn out_of_range_project_selection_falls_back_to_main() {
    // プロジェクト数が更新された直後でも、存在しない選択位置は Main に戻して破綻を避ける。
    let state = create_app_state(
        vec![snapshot("api")],
        AppOptions {
            suggestions_enabled: false,
        },
    );

    let selected = select_project_by_index(state, 999);

    assert_eq!(selected.selected_project, "Main");
}

#[test]
fn selected_queue_index_stays_inside_queue_bounds() {
    // 右キューの選択位置は、表示中のキュー件数を超えないように丸める。
    let state = create_app_state(
        vec![
            snapshot_with_status("api", SessionStatus::Failed),
            snapshot_with_status("web", SessionStatus::Completed),
        ],
        AppOptions {
            suggestions_enabled: true,
        },
    );

    let selected = select_queue_by_index(state, 99);

    assert_eq!(selected.selected_queue_index, 1);
}

#[test]
fn selected_queue_reprompt_draft_uses_suggested_prompt() {
    // 再プロンプト可能な項目は、送信前にユーザーが確認できる下書きを作る。
    let state = create_app_state(
        vec![snapshot_with_status("api", SessionStatus::Failed)],
        AppOptions {
            suggestions_enabled: true,
        },
    );

    let draft = reprompt_draft_for_selected_queue(&state).expect("failed item has draft");

    assert!(draft.contains("api"));
    assert!(draft.contains("失敗原因"));
}

#[test]
fn manager_summary_includes_cross_project_status_counts() {
    // Manager Codexの帯には、横断判断に必要な主要件数をまとめて出す。
    let state = create_app_state(
        vec![
            snapshot_with_status("api", SessionStatus::Running),
            snapshot_with_status("web", SessionStatus::WaitingApproval),
            snapshot_with_status("worker", SessionStatus::Failed),
            snapshot_with_status("docs", SessionStatus::Completed),
        ],
        AppOptions {
            suggestions_enabled: true,
        },
    );

    assert!(state.manager_summary.contains("running=1"));
    assert!(state.manager_summary.contains("approval=1"));
    assert!(state.manager_summary.contains("failed=1"));
    assert!(state.manager_summary.contains("completed=1"));
}

fn snapshot(project: &str) -> codex_manager_cli::session::SessionSnapshot {
    snapshot_with_status(project, SessionStatus::Running)
}

fn snapshot_with_status(
    project: &str,
    status: SessionStatus,
) -> codex_manager_cli::session::SessionSnapshot {
    create_session_snapshot(SessionInput {
        project_path: Some(format!("/repo/{project}")),
        thread_id: Some(format!("thread-{project}")),
        pid: Some(42),
        tty: Some("ttys042".into()),
        backend: BackendKind::ExternalTty,
        status,
        latest_lines: vec!["checking files".into(), "running tests".into()],
        pending_action: None,
        last_updated: Some("2026-06-19T12:00:00Z".into()),
    })
}
