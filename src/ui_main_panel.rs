use crate::app_state::{reprompt_draft_for_selected_queue, ActiveView, AppState};
use ratatui::text::Line;

pub(crate) fn main_panel_lines(state: &AppState) -> Vec<Line<'_>> {
    match state.active_view {
        ActiveView::Sessions => session_view_lines(state),
        ActiveView::Settings => settings_view_lines(state),
        ActiveView::Help => help_view_lines(),
        ActiveView::ActionPreview => action_preview_lines(state),
    }
}

pub(crate) fn main_panel_title(state: &AppState) -> String {
    match state.active_view {
        ActiveView::Settings => return "Settings".to_string(),
        ActiveView::Help => return "Help".to_string(),
        ActiveView::ActionPreview => return "Action Preview".to_string(),
        ActiveView::Sessions => {}
    }

    if state.selected_project == "Main" {
        return "Main".to_string();
    }

    format!("Project Detail: {}", state.selected_project)
}

fn session_view_lines(state: &AppState) -> Vec<Line<'_>> {
    let mut lines = vec![Line::from(format!("Selected: {}", state.selected_project))];

    lines.extend(session_lines(state));
    lines.extend(reprompt_draft_lines(state));
    lines
}

fn session_lines(state: &AppState) -> Vec<Line<'_>> {
    if state.selected_project_sessions.is_empty() {
        return vec![Line::from("No active Codex sessions")];
    }

    state
        .selected_project_sessions
        .iter()
        .flat_map(session_lines_for_snapshot)
        .collect()
}

fn session_lines_for_snapshot(session: &crate::session::SessionSnapshot) -> Vec<Line<'_>> {
    let header = format!(
        "{} | {} | thread={} | pid={} | tty={} | {}",
        session.project_name,
        session.status.label(),
        session.thread_id.as_deref().unwrap_or("-"),
        session
            .pid
            .map(|pid| pid.to_string())
            .unwrap_or_else(|| "-".to_string()),
        session.tty.as_deref().unwrap_or("-"),
        session.backend.label()
    );
    let latest = session
        .latest_lines
        .iter()
        .map(|line| Line::from(format!("  {line}")));

    std::iter::once(Line::from(header)).chain(latest).collect()
}

fn reprompt_draft_lines(state: &AppState) -> Vec<Line<'_>> {
    reprompt_draft_for_selected_queue(state)
        .map(|draft| {
            vec![
                Line::from(""),
                Line::from(format!("Reprompt Draft: {draft}")),
            ]
        })
        .unwrap_or_default()
}

fn settings_view_lines(state: &AppState) -> Vec<Line<'_>> {
    state
        .settings_lines
        .iter()
        .map(|line| Line::from(line.as_str()))
        .collect()
}

fn help_view_lines() -> Vec<Line<'static>> {
    vec![
        Line::from("j/k or arrows: project"),
        Line::from("Tab / Shift+Tab: queue"),
        Line::from("Enter: reprompt draft"),
        Line::from("s: settings"),
        Line::from("?: help"),
        Line::from("a: action preview"),
        Line::from("l: launch Codex preview"),
        Line::from("e: nvim preview"),
        Line::from("q/Esc: exit"),
    ]
}

fn action_preview_lines(state: &AppState) -> Vec<Line<'_>> {
    state
        .action_preview
        .as_deref()
        .map(|preview| vec![Line::from(preview)])
        .unwrap_or_else(|| vec![Line::from("No action selected")])
}
