use crate::{
    app_state::{
        create_app_state, reprompt_draft_for_selected_queue, select_project_by_index,
        select_queue_by_index, show_action_preview, show_help, show_settings, AppOptions, AppState,
    },
    discovery::current_sessions,
    interactive::{handle_key_event, InteractiveCommand, InteractiveState, InteractiveView},
    settings::default_settings,
    ui::draw_main,
};
use crossterm::{
    event::{self, Event, KeyEvent, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{
    io::{self, IsTerminal, Stdout},
    time::Duration,
};

pub fn run_interactive() -> Result<(), String> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("interactive mode requires a terminal".to_string());
    }

    run_terminal(io::stdout())
}

fn run_terminal(stdout: Stdout) -> Result<(), String> {
    // 端末をraw modeと代替画面に切り替え、終了時に必ず元の表示へ戻す。
    enable_raw_mode().map_err(terminal_error)?;
    let mut terminal = enter_alternate_screen(stdout)?;
    let loop_result = run_event_loop(&mut terminal);
    let restore_result = restore_terminal(&mut terminal);

    match (loop_result, restore_result) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}

fn run_event_loop(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<(), String> {
    let mut interactive_state = InteractiveState::new(0);

    loop {
        let app_state = create_current_app_state(&interactive_state);
        let project_count = app_state.projects.len();
        let queue_count = app_state.queue_items.len();

        terminal
            .draw(|frame| draw_main(frame, &app_state))
            .map_err(terminal_error)?;

        if let Some(event) = read_key_event()? {
            let (next_state, command) =
                handle_key_event(&interactive_state, event, project_count, queue_count);
            interactive_state = next_state;

            if command == InteractiveCommand::Exit {
                return Ok(());
            }
        }
    }
}

fn create_current_app_state(interactive_state: &InteractiveState) -> AppState {
    let state = create_app_state(
        current_sessions(),
        AppOptions {
            suggestions_enabled: true,
        },
    );

    let state = select_project_by_index(state, interactive_state.selected_project_index);

    let state = select_queue_by_index(state, interactive_state.selected_queue_index);

    apply_active_view(state, interactive_state)
}

fn apply_active_view(state: AppState, interactive_state: &InteractiveState) -> AppState {
    match interactive_state.active_view {
        InteractiveView::Sessions => state,
        InteractiveView::Settings => show_settings(state, &default_settings()),
        InteractiveView::Help => show_help(state),
        InteractiveView::ActionPreview => {
            let preview = reprompt_draft_for_selected_queue(&state)
                .unwrap_or_else(|| "選択中キューの確認アクションはありません。".to_string());
            show_action_preview(state, &preview)
        }
        InteractiveView::LaunchPreview => show_action_preview(
            state,
            "Codex起動は信頼済みプロジェクトで確認後に実行します。",
        ),
        InteractiveView::EditorPreview => show_action_preview(
            state,
            "nvim起動は信頼済みプロジェクトで確認後に実行します。",
        ),
    }
}

fn read_key_event() -> Result<Option<KeyEvent>, String> {
    // キー入力を短い間隔で確認し、入力がない場合も再描画できるようにする。
    if !event::poll(Duration::from_millis(250)).map_err(terminal_error)? {
        return Ok(None);
    }

    match event::read().map_err(terminal_error)? {
        Event::Key(key) if key.kind == KeyEventKind::Press => Ok(Some(key)),
        _ => Ok(None),
    }
}

fn enter_alternate_screen(
    mut stdout: Stdout,
) -> Result<Terminal<CrosstermBackend<Stdout>>, String> {
    execute!(stdout, EnterAlternateScreen).map_err(terminal_error)?;
    Terminal::new(CrosstermBackend::new(stdout)).map_err(terminal_error)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> Result<(), String> {
    // raw mode、代替画面、カーソル表示を復元して、終了後のシェル操作に影響を残さない。
    let raw_mode = disable_raw_mode().map_err(terminal_error);
    let screen = execute!(terminal.backend_mut(), LeaveAlternateScreen).map_err(terminal_error);
    let cursor = terminal.show_cursor().map_err(terminal_error);

    raw_mode?;
    screen?;
    cursor?;

    Ok(())
}

fn terminal_error(error: impl std::fmt::Display) -> String {
    format!("terminal error: {error}")
}
