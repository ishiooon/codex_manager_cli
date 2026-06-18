use crate::{
    queue::{create_queue_items, QueueItem, QueueOptions},
    session::SessionSnapshot,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppOptions {
    pub suggestions_enabled: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppState {
    pub manager_summary: String,
    pub projects: Vec<String>,
    pub sessions: Vec<SessionSnapshot>,
    pub queue_items: Vec<QueueItem>,
    pub selected_project: String,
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
        manager_summary: manager_summary(&sessions, queue_items.len()),
        projects,
        sessions,
        queue_items,
        selected_project: "Main".to_string(),
    }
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

fn manager_summary(sessions: &[SessionSnapshot], queue_count: usize) -> String {
    format!(
        "監視中: {} sessions / queue: {} items / mode: 半自動",
        sessions.len(),
        queue_count
    )
}
