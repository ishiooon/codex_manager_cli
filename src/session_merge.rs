use crate::session::{BackendKind, SessionSnapshot, SessionStatus};

pub fn merge_session_snapshots(snapshots: Vec<SessionSnapshot>) -> Vec<SessionSnapshot> {
    let mut merged = snapshots.into_iter().fold(Vec::new(), upsert_snapshot);
    merged.sort_by(|left, right| left.project_name.cmp(&right.project_name));
    merged
}

fn upsert_snapshot(
    mut snapshots: Vec<SessionSnapshot>,
    next: SessionSnapshot,
) -> Vec<SessionSnapshot> {
    let Some(index) = snapshots
        .iter()
        .position(|current| same_session(current, &next))
    else {
        snapshots.push(next);
        return snapshots;
    };

    let current = snapshots.remove(index);
    snapshots.push(merge_pair(current, next));
    snapshots
}

fn same_session(left: &SessionSnapshot, right: &SessionSnapshot) -> bool {
    same_optional(&left.thread_id, &right.thread_id)
        || same_optional(&left.pid, &right.pid)
        || same_optional(&left.project_path, &right.project_path)
}

fn merge_pair(left: SessionSnapshot, right: SessionSnapshot) -> SessionSnapshot {
    let (primary, secondary) = if snapshot_priority(&right) > snapshot_priority(&left) {
        (right, left)
    } else {
        (left, right)
    };

    complete_snapshot(primary, secondary)
}

fn complete_snapshot(mut primary: SessionSnapshot, secondary: SessionSnapshot) -> SessionSnapshot {
    primary.project_path = primary.project_path.or(secondary.project_path);
    primary.thread_id = primary.thread_id.or(secondary.thread_id);
    primary.pid = primary.pid.or(secondary.pid);
    primary.tty = primary.tty.or(secondary.tty);
    primary.pending_action = primary.pending_action.or(secondary.pending_action);
    primary.last_updated = max_time(primary.last_updated, secondary.last_updated);

    if primary.latest_lines.is_empty() {
        primary.latest_lines = secondary.latest_lines;
    }
    if primary.status == SessionStatus::Running && is_waiting(&secondary.status) {
        primary.status = secondary.status;
    }

    primary
}

fn same_optional<T: Eq>(left: &Option<T>, right: &Option<T>) -> bool {
    matches!((left, right), (Some(left), Some(right)) if left == right)
}

fn snapshot_priority(snapshot: &SessionSnapshot) -> u8 {
    backend_priority(&snapshot.backend) + status_priority(&snapshot.status)
}

fn backend_priority(backend: &BackendKind) -> u8 {
    match backend {
        BackendKind::HistoryOnly => 0,
        BackendKind::ExternalTty | BackendKind::ManagedPty | BackendKind::AppServer => 10,
    }
}

fn status_priority(status: &SessionStatus) -> u8 {
    match status {
        SessionStatus::WaitingApproval | SessionStatus::WaitingInput => 5,
        SessionStatus::Running | SessionStatus::Stalled => 4,
        SessionStatus::Failed | SessionStatus::Stopped => 3,
        SessionStatus::Completed => 2,
        SessionStatus::Idle => 0,
    }
}

fn is_waiting(status: &SessionStatus) -> bool {
    matches!(
        status,
        SessionStatus::WaitingApproval | SessionStatus::WaitingInput
    )
}

fn max_time(left: Option<String>, right: Option<String>) -> Option<String> {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.max(right)),
        (Some(left), None) => Some(left),
        (None, Some(right)) => Some(right),
        (None, None) => None,
    }
}
