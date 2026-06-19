use crate::interactive::{InteractiveState, InteractiveView};

pub(crate) fn move_down(state: &InteractiveState, project_count: usize) -> InteractiveState {
    let last_index = project_count.saturating_sub(1);

    InteractiveState {
        selected_project_index: state
            .selected_project_index
            .saturating_add(1)
            .min(last_index),
        selected_queue_index: state.selected_queue_index,
        active_view: state.active_view.clone(),
    }
}

pub(crate) fn move_up(state: &InteractiveState) -> InteractiveState {
    InteractiveState {
        selected_project_index: state.selected_project_index.saturating_sub(1),
        selected_queue_index: state.selected_queue_index,
        active_view: state.active_view.clone(),
    }
}

pub(crate) fn move_queue_down(state: &InteractiveState, queue_count: usize) -> InteractiveState {
    let last_index = queue_count.saturating_sub(1);

    InteractiveState {
        selected_project_index: state.selected_project_index,
        selected_queue_index: state.selected_queue_index.saturating_add(1).min(last_index),
        active_view: state.active_view.clone(),
    }
}

pub(crate) fn move_queue_up(state: &InteractiveState) -> InteractiveState {
    InteractiveState {
        selected_project_index: state.selected_project_index,
        selected_queue_index: state.selected_queue_index.saturating_sub(1),
        active_view: state.active_view.clone(),
    }
}

pub(crate) fn show_view(
    state: &InteractiveState,
    active_view: InteractiveView,
) -> InteractiveState {
    InteractiveState {
        selected_project_index: state.selected_project_index,
        selected_queue_index: state.selected_queue_index,
        active_view,
    }
}

pub(crate) fn show_sessions(mut state: InteractiveState) -> InteractiveState {
    state.active_view = InteractiveView::Sessions;
    state
}
