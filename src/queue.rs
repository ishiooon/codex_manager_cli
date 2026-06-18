use std::cmp::Ordering;

use crate::session::{SessionSnapshot, SessionStatus};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum QueueKind {
    Approval,
    Input,
    Completed,
    Failed,
    Stopped,
    Stalled,
}

impl QueueKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Approval => "approval",
            Self::Input => "input",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Stalled => "stalled",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueueOptions {
    pub suggestions_enabled: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueueItem {
    pub project_name: String,
    pub kind: QueueKind,
    pub urgent: bool,
    pub can_reprompt: bool,
    pub suggested_prompt: Option<String>,
    pub occurred_at: Option<String>,
}

pub fn create_queue_items(snapshots: &[SessionSnapshot], options: QueueOptions) -> Vec<QueueItem> {
    let mut items = snapshots
        .iter()
        .filter_map(|snapshot| create_queue_item(snapshot, &options))
        .collect::<Vec<_>>();

    items.sort_by(compare_queue_time);
    items
}

fn compare_queue_time(left: &QueueItem, right: &QueueItem) -> Ordering {
    match (&left.occurred_at, &right.occurred_at) {
        (Some(left_time), Some(right_time)) => left_time.cmp(right_time),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.project_name.cmp(&right.project_name),
    }
}

fn create_queue_item(snapshot: &SessionSnapshot, options: &QueueOptions) -> Option<QueueItem> {
    let (kind, urgent, can_reprompt) = queue_shape(&snapshot.status)?;
    let suggested_prompt = suggested_prompt(snapshot, &kind, options);

    Some(QueueItem {
        project_name: snapshot.project_name.clone(),
        kind,
        urgent,
        can_reprompt,
        suggested_prompt,
        occurred_at: snapshot.last_updated.clone(),
    })
}

fn queue_shape(status: &SessionStatus) -> Option<(QueueKind, bool, bool)> {
    match status {
        SessionStatus::WaitingApproval => Some((QueueKind::Approval, true, false)),
        SessionStatus::WaitingInput => Some((QueueKind::Input, true, true)),
        SessionStatus::Completed => Some((QueueKind::Completed, false, true)),
        SessionStatus::Failed => Some((QueueKind::Failed, false, true)),
        SessionStatus::Stopped => Some((QueueKind::Stopped, false, true)),
        SessionStatus::Stalled => Some((QueueKind::Stalled, true, true)),
        SessionStatus::Running | SessionStatus::Idle => None,
    }
}

fn suggested_prompt(
    snapshot: &SessionSnapshot,
    kind: &QueueKind,
    options: &QueueOptions,
) -> Option<String> {
    if !options.suggestions_enabled || is_simple_approval(snapshot) {
        return None;
    }

    match kind {
        QueueKind::Completed => Some("次に進める作業を確認してください。".to_string()),
        QueueKind::Failed => Some("失敗原因を要約して、修正案を提示してください。".to_string()),
        QueueKind::Stopped => {
            Some("停止した理由を確認して、再開手順を提案してください。".to_string())
        }
        QueueKind::Stalled => Some("現在詰まっている点を短く報告してください。".to_string()),
        QueueKind::Input => Some("不足している入力内容を確認してください。".to_string()),
        QueueKind::Approval => Some("承認が必要な操作の影響を説明してください。".to_string()),
    }
}

fn is_simple_approval(snapshot: &SessionSnapshot) -> bool {
    snapshot.pending_action.as_deref() == Some("yes_no_approval")
}
