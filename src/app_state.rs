use crate::{
    app_summary::manager_summary,
    queue::{create_queue_items, QueueItem, QueueOptions},
    session::SessionSnapshot,
};

pub use crate::app_views::{show_action_preview, show_help, show_settings};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppOptions {
    pub suggestions_enabled: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppState {
    pub active_view: ActiveView,
    pub action_preview: Option<String>,
    pub manager_summary: String,
    pub projects: Vec<String>,
    pub sessions: Vec<SessionSnapshot>,
    pub settings_lines: Vec<String>,
    pub queue_items: Vec<QueueItem>,
    pub selected_queue_index: usize,
    pub selected_project: String,
    pub selected_project_sessions: Vec<SessionSnapshot>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActiveView {
    Sessions,
    Settings,
    Help,
    ActionPreview,
}

pub fn create_app_state(sessions: Vec<SessionSnapshot>, options: AppOptions) -> AppState {
    let projects = project_names(&sessions);
    let queue_items = create_queue_items(
        &sessions,
        QueueOptions {
            suggestions_enabled: options.suggestions_enabled,
        },
    );

    AppState {
        active_view: ActiveView::Sessions,
        action_preview: None,
        manager_summary: manager_summary(&sessions, queue_items.len()),
        projects,
        settings_lines: Vec::new(),
        selected_project_sessions: sessions.clone(),
        sessions,
        queue_items,
        selected_queue_index: 0,
        selected_project: "Main".to_string(),
    }
}

/// キー操作で得た位置から、中央画面に表示する管理対象名を決める。
pub fn select_project_by_index(mut state: AppState, selected_index: usize) -> AppState {
    state.selected_project = state
        .projects
        .get(selected_index)
        .cloned()
        .unwrap_or_else(|| "Main".to_string());
    state.selected_project_sessions = selected_sessions(&state);

    state
}

/// キー操作で得た位置から、右キューで表示する選択行を決める。
pub fn select_queue_by_index(mut state: AppState, selected_index: usize) -> AppState {
    state.selected_queue_index = capped_index(selected_index, state.queue_items.len());

    state
}

/// 選択中キュー項目に対して、実送信前に確認する再プロンプト下書きを作る。
pub fn reprompt_draft_for_selected_queue(state: &AppState) -> Option<String> {
    let item = selected_queue_item(state)?;

    if !item.can_reprompt {
        return None;
    }

    let prompt = item
        .suggested_prompt
        .clone()
        .unwrap_or_else(|| "現在の状況を要約して、次の手順を提案してください。".to_string());

    Some(format!("{}: {}", item.project_name, prompt))
}

fn project_names(sessions: &[SessionSnapshot]) -> Vec<String> {
    let mut projects = vec!["Main".to_string()];

    for session in sessions {
        if !projects.contains(&session.project_name) {
            projects.push(session.project_name.clone());
        }
    }

    projects
}

fn selected_sessions(state: &AppState) -> Vec<SessionSnapshot> {
    if state.selected_project == "Main" {
        return state.sessions.clone();
    }

    state
        .sessions
        .iter()
        .filter(|session| session.project_name == state.selected_project)
        .cloned()
        .collect()
}

fn selected_queue_item(state: &AppState) -> Option<&QueueItem> {
    state.queue_items.get(state.selected_queue_index)
}

fn capped_index(selected_index: usize, item_count: usize) -> usize {
    selected_index.min(item_count.saturating_sub(1))
}
