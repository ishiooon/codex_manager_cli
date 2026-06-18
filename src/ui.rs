use crate::{
    app_state::AppState,
    ui_panels::{main_panel, manager_panel, project_list, queue_panel},
};
use ratatui::{
    backend::TestBackend,
    buffer::Buffer,
    layout::{Constraint, Direction, Layout},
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
