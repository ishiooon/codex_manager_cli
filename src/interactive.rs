use crossterm::event::{KeyCode, KeyEvent};

/// 対話TUIで現在選ばれている管理対象の位置を保持する。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InteractiveState {
    pub selected_project_index: usize,
    pub selected_queue_index: usize,
}

/// キー入力後に、画面を継続するか終了するかを表す。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InteractiveCommand {
    Continue,
    Exit,
    ShowRepromptDraft,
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
            move_down(state, project_count),
            InteractiveCommand::Continue,
        ),
        KeyCode::Up | KeyCode::Char('k') => (move_up(state), InteractiveCommand::Continue),
        KeyCode::Tab => (
            move_queue_down(state, queue_count),
            InteractiveCommand::Continue,
        ),
        KeyCode::BackTab => (move_queue_up(state), InteractiveCommand::Continue),
        KeyCode::Enter => (state.clone(), InteractiveCommand::ShowRepromptDraft),
        _ => (state.clone(), InteractiveCommand::Continue),
    }
}

impl InteractiveState {
    /// 起動直後やテストで使う選択位置を明示して状態を作る。
    pub fn new(selected_project_index: usize) -> Self {
        Self {
            selected_project_index,
            selected_queue_index: 0,
        }
    }

    /// プロジェクトとキューの選択位置を明示して、テスト用の状態を作る。
    pub fn with_queue(selected_project_index: usize, selected_queue_index: usize) -> Self {
        Self {
            selected_project_index,
            selected_queue_index,
        }
    }
}

fn move_down(state: &InteractiveState, project_count: usize) -> InteractiveState {
    let last_index = project_count.saturating_sub(1);

    InteractiveState {
        selected_project_index: state
            .selected_project_index
            .saturating_add(1)
            .min(last_index),
        selected_queue_index: state.selected_queue_index,
    }
}

fn move_up(state: &InteractiveState) -> InteractiveState {
    InteractiveState {
        selected_project_index: state.selected_project_index.saturating_sub(1),
        selected_queue_index: state.selected_queue_index,
    }
}

fn move_queue_down(state: &InteractiveState, queue_count: usize) -> InteractiveState {
    let last_index = queue_count.saturating_sub(1);

    InteractiveState {
        selected_project_index: state.selected_project_index,
        selected_queue_index: state.selected_queue_index.saturating_add(1).min(last_index),
    }
}

fn move_queue_up(state: &InteractiveState) -> InteractiveState {
    InteractiveState {
        selected_project_index: state.selected_project_index,
        selected_queue_index: state.selected_queue_index.saturating_sub(1),
    }
}
