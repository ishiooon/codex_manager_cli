use crossterm::event::{KeyCode, KeyEvent};

use crate::interactive_navigation::{
    move_down, move_queue_down, move_queue_up, move_up, show_sessions, show_view,
};

/// 対話TUIで現在選ばれている管理対象の位置を保持する。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InteractiveState {
    pub selected_project_index: usize,
    pub selected_queue_index: usize,
    pub active_view: InteractiveView,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InteractiveView {
    Sessions,
    Settings,
    Help,
    ActionPreview,
    LaunchPreview,
    EditorPreview,
}

/// キー入力後に、画面を継続するか終了するかを表す。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InteractiveCommand {
    Continue,
    Exit,
    ShowRepromptDraft,
    ShowHelp,
    ShowSettings,
    PreviewAction,
    PreviewLaunch,
    PreviewEditor,
}

/// キー入力を受け取り、管理対象の選択位置または終了要求へ変換する。
pub fn handle_key_event(
    state: &InteractiveState,
    event: KeyEvent,
    project_count: usize,
    queue_count: usize,
) -> (InteractiveState, InteractiveCommand) {
    match event.code {
        KeyCode::Char('q') | KeyCode::Esc => (state.clone(), InteractiveCommand::Exit),
        KeyCode::Down | KeyCode::Char('j') => (
            show_sessions(move_down(state, project_count)),
            InteractiveCommand::Continue,
        ),
        KeyCode::Up | KeyCode::Char('k') => {
            (show_sessions(move_up(state)), InteractiveCommand::Continue)
        }
        KeyCode::Tab => (
            show_sessions(move_queue_down(state, queue_count)),
            InteractiveCommand::Continue,
        ),
        KeyCode::BackTab => (
            show_sessions(move_queue_up(state)),
            InteractiveCommand::Continue,
        ),
        KeyCode::Enter => (state.clone(), InteractiveCommand::ShowRepromptDraft),
        KeyCode::Char('?') => (
            show_view(state, InteractiveView::Help),
            InteractiveCommand::ShowHelp,
        ),
        KeyCode::Char('s') => (
            show_view(state, InteractiveView::Settings),
            InteractiveCommand::ShowSettings,
        ),
        KeyCode::Char('a') => (
            show_view(state, InteractiveView::ActionPreview),
            InteractiveCommand::PreviewAction,
        ),
        KeyCode::Char('l') => (
            show_view(state, InteractiveView::LaunchPreview),
            InteractiveCommand::PreviewLaunch,
        ),
        KeyCode::Char('e') => (
            show_view(state, InteractiveView::EditorPreview),
            InteractiveCommand::PreviewEditor,
        ),
        _ => (state.clone(), InteractiveCommand::Continue),
    }
}

impl InteractiveState {
    /// 起動直後やテストで使う選択位置を明示して状態を作る。
    pub fn new(selected_project_index: usize) -> Self {
        Self {
            selected_project_index,
            selected_queue_index: 0,
            active_view: InteractiveView::Sessions,
        }
    }

    /// プロジェクトとキューの選択位置を明示して、テスト用の状態を作る。
    pub fn with_queue(selected_project_index: usize, selected_queue_index: usize) -> Self {
        Self {
            selected_project_index,
            selected_queue_index,
            active_view: InteractiveView::Sessions,
        }
    }
}
