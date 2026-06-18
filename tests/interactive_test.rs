use codex_manager_cli::interactive::{handle_key_event, InteractiveCommand, InteractiveState};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[test]
fn down_key_selects_next_project() {
    // 管理対象一覧では、下キーで次のプロジェクトを選択する。
    let state = InteractiveState::new(0);
    let (next, command) = handle_key_event(&state, key(KeyCode::Down), 3, 1);

    assert_eq!(next.selected_project_index, 1);
    assert_eq!(command, InteractiveCommand::Continue);
}

#[test]
fn up_key_selects_previous_project() {
    // 管理対象一覧では、上キーで前のプロジェクトへ戻る。
    let state = InteractiveState::new(1);
    let (next, command) = handle_key_event(&state, key(KeyCode::Up), 3, 1);

    assert_eq!(next.selected_project_index, 0);
    assert_eq!(command, InteractiveCommand::Continue);
}

#[test]
fn selection_stays_inside_project_bounds() {
    // 一覧の端でさらに移動しても、存在しないプロジェクトは選択しない。
    let first = InteractiveState::new(0);
    let last = InteractiveState::new(2);

    let (from_first, _) = handle_key_event(&first, key(KeyCode::Up), 3, 1);
    let (from_last, _) = handle_key_event(&last, key(KeyCode::Down), 3, 1);

    assert_eq!(from_first.selected_project_index, 0);
    assert_eq!(from_last.selected_project_index, 2);
}

#[test]
fn quit_keys_request_exit() {
    // q と Esc は対話TUIを閉じる明示操作として扱う。
    let state = InteractiveState::new(0);

    let (_, by_q) = handle_key_event(&state, key(KeyCode::Char('q')), 1, 1);
    let (_, by_escape) = handle_key_event(&state, key(KeyCode::Esc), 1, 1);

    assert_eq!(by_q, InteractiveCommand::Exit);
    assert_eq!(by_escape, InteractiveCommand::Exit);
}

#[test]
fn tab_keys_move_queue_selection_inside_bounds() {
    // 右キューはTab系キーで選択し、範囲外には進めない。
    let state = InteractiveState::new(0);
    let (next, command) = handle_key_event(&state, key(KeyCode::Tab), 1, 3);
    let (last, _) = handle_key_event(&InteractiveState::with_queue(0, 2), key(KeyCode::Tab), 1, 3);
    let (first, _) = handle_key_event(
        &InteractiveState::with_queue(0, 0),
        key(KeyCode::BackTab),
        1,
        3,
    );

    assert_eq!(next.selected_queue_index, 1);
    assert_eq!(last.selected_queue_index, 2);
    assert_eq!(first.selected_queue_index, 0);
    assert_eq!(command, InteractiveCommand::Continue);
}

#[test]
fn enter_requests_reprompt_draft() {
    // Enterは送信ではなく、選択中キュー項目の再プロンプト下書きを表示する要求にする。
    let state = InteractiveState::new(0);
    let (_, command) = handle_key_event(&state, key(KeyCode::Enter), 1, 1);

    assert_eq!(command, InteractiveCommand::ShowRepromptDraft);
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}
