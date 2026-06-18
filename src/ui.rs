use crate::app_state::AppState;
use ratatui::{
    backend::TestBackend,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout},
    text::Line,
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame, Terminal,
};
use unicode_width::UnicodeWidthStr;

pub fn render_state_to_text(state: &AppState, width: u16, height: u16) -> std::io::Result<String> {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend)?;

    terminal.draw(|frame| draw_main(frame, state))?;

    Ok(buffer_text(terminal.backend().buffer()))
}

pub fn draw_main(frame: &mut Frame, state: &AppState) {
    let root = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(74), Constraint::Percentage(26)])
        .split(frame.area());
    let left = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(7), Constraint::Min(0)])
        .split(root[0]);
    let lower = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(30), Constraint::Percentage(70)])
        .split(left[1]);

    frame.render_widget(manager_panel(state), left[0]);
    frame.render_widget(project_list(state), lower[0]);
    frame.render_widget(main_panel(state), lower[1]);
    frame.render_widget(queue_panel(state), root[1]);
}

fn manager_panel(state: &AppState) -> Paragraph<'_> {
    Paragraph::new(vec![
        Line::from("Manager Codex"),
        Line::from(state.manager_summary.as_str()),
        Line::from("次の作業相談と横断優先順位をここに集約します。"),
    ])
    .block(Block::default().borders(Borders::ALL).title("Manager"))
}

fn project_list(state: &AppState) -> List<'_> {
    let items = state
        .projects
        .iter()
        .map(|project| ListItem::new(project.as_str()))
        .collect::<Vec<_>>();

    List::new(items).block(Block::default().borders(Borders::ALL).title("管理対象"))
}

fn main_panel(state: &AppState) -> Paragraph<'_> {
    Paragraph::new(session_lines(state)).block(Block::default().borders(Borders::ALL).title("Main"))
}

fn queue_panel(state: &AppState) -> List<'_> {
    let items = state
        .queue_items
        .iter()
        .map(|item| {
            let marker = if item.urgent { "!" } else { "-" };
            ListItem::new(format!(
                "{marker} {} {}",
                item.kind.label(),
                item.project_name
            ))
        })
        .collect::<Vec<_>>();

    List::new(items).block(Block::default().borders(Borders::ALL).title("横断キュー"))
}

fn session_lines(state: &AppState) -> Vec<Line<'_>> {
    if state.sessions.is_empty() {
        return vec![Line::from("No active Codex sessions")];
    }

    state
        .sessions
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

fn buffer_text(buffer: &Buffer) -> String {
    let mut text = String::new();

    for row in buffer.content().chunks(buffer.area.width as usize) {
        let mut skip = 0;

        for cell in row {
            if skip == 0 {
                text.push_str(cell.symbol());
                skip = cell.symbol().width().saturating_sub(1);
            } else {
                skip -= 1;
            }
        }

        text.push('\n');
    }

    text
}
