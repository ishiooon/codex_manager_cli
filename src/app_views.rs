use crate::{
    app_state::{ActiveView, AppState},
    settings::ManagerSettings,
};

pub fn show_settings(mut state: AppState, settings: &ManagerSettings) -> AppState {
    state.active_view = ActiveView::Settings;
    state.settings_lines = settings_lines(settings);
    state
}

pub fn show_help(mut state: AppState) -> AppState {
    state.active_view = ActiveView::Help;
    state
}

pub fn show_action_preview(mut state: AppState, preview: &str) -> AppState {
    state.active_view = ActiveView::ActionPreview;
    state.action_preview = Some(preview.to_string());
    state
}

fn settings_lines(settings: &ManagerSettings) -> Vec<String> {
    vec![
        format!("global_mode: {}", settings.global_mode.label()),
        format!("suggestions: {}", settings.suggestions_enabled),
        format!(
            "conversation_logging: {}",
            settings.conversation_logging_enabled
        ),
        format!("backend: {}", settings.backend_preference.label()),
        format!("storage_root: {}", settings.storage_root),
        format!("trusted_projects: {}", settings.trusted_project_paths.len()),
    ]
}
