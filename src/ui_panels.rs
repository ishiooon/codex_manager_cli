use crate::{
    app_state::AppState,
    ui_main_panel::{main_panel_lines, main_panel_title},
};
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

fn queue_marker(state: &AppState, index: usize, urgent: bool) -> &'static str {
    if index == state.selected_queue_index {
        return ">";
    }

    if urgent {
        return "!";
    }

    "-"
}
