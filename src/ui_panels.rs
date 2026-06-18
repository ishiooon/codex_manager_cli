use crate::app_state::{reprompt_draft_for_selected_queue, AppState};
use ratatui::{
    text::Line,
    widgets::{Block, Borders, List, ListItem, Paragraph},
};

pub fn manager_panel(state: &AppState) -> Paragraph<'_> {
    Paragraph::new(vec![
        Line::from("Manager Codex"),
        Line::from(state.manager_summary.as_str()),
        Line::from("次の作業相談と横断優先順位をここに集約します。"),
    ])
    .block(Block::default().borders(Borders::ALL).title("Manager"))
}

pub fn project_list(state: &AppState) -> List<'_> {
    let items = state
        .projects
        .iter()
        .map(|project| {
            // 一覧の中で現在位置がすぐ分かるよう、選択中の行だけ記号を付ける。
            let marker = if project == &state.selected_project {
                ">"
            } else {
                " "
            };

            ListItem::new(format!("{marker} {project}"))
        })
        .collect::<Vec<_>>();

    List::new(items).block(Block::default().borders(Borders::ALL).title("管理対象"))
}

pub fn main_panel(state: &AppState) -> Paragraph<'_> {
    Paragraph::new(main_panel_lines(state)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(main_panel_title(state)),
    )
}

pub fn queue_panel(state: &AppState) -> List<'_> {
    let items = state
        .queue_items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let marker = queue_marker(state, index, item.urgent);
            ListItem::new(format!(
                "{marker} {} {}",
                item.kind.label(),
                item.project_name
            ))
        })
        .collect::<Vec<_>>();

    List::new(items).block(Block::default().borders(Borders::ALL).title("横断キュー"))
}

fn main_panel_lines(state: &AppState) -> Vec<Line<'_>> {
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
        .flat_map(|session| {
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

            std::iter::once(Line::from(header))
                .chain(latest)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn main_panel_title(state: &AppState) -> String {
    if state.selected_project == "Main" {
        return "Main".to_string();
    }

    format!("Project Detail: {}", state.selected_project)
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

fn queue_marker(state: &AppState, index: usize, urgent: bool) -> &'static str {
    if index == state.selected_queue_index {
        return ">";
    }

    if urgent {
        return "!";
    }

    "-"
}
