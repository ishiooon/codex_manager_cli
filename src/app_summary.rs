use crate::session::{SessionSnapshot, SessionStatus};

#[derive(Clone, Debug, Eq, PartialEq)]
struct StatusCounts {
    running: usize,
    approval: usize,
    failed: usize,
    completed: usize,
}

pub(crate) fn manager_summary(sessions: &[SessionSnapshot], queue_count: usize) -> String {
    let counts = status_counts(sessions);

    format!(
        "監視中: {} sessions / queue: {} items / running={} approval={} failed={} completed={} / mode: 半自動",
        sessions.len(),
        queue_count,
        counts.running,
        counts.approval,
        counts.failed,
        counts.completed
    )
}

fn status_counts(sessions: &[SessionSnapshot]) -> StatusCounts {
    sessions.iter().fold(
        StatusCounts {
            running: 0,
            approval: 0,
            failed: 0,
            completed: 0,
        },
        count_status,
    )
}

fn count_status(mut counts: StatusCounts, session: &SessionSnapshot) -> StatusCounts {
    match session.status {
        SessionStatus::Running => counts.running += 1,
        SessionStatus::WaitingApproval => counts.approval += 1,
        SessionStatus::Failed => counts.failed += 1,
        SessionStatus::Completed => counts.completed += 1,
        _ => {}
    }

    counts
}
