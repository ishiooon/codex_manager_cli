use crate::settings::ManagerSettings;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ActionKind {
    Reprompt,
    LaunchCodex,
    Interrupt,
    ExplainApproval,
    OpenEditor,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfirmationLevel {
    None,
    Confirm,
    Blocked,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionRequest {
    pub project_name: String,
    pub project_path: Option<String>,
    pub kind: ActionKind,
    pub prompt: Option<String>,
    pub pending_action: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionPlan {
    pub summary: String,
    pub detail: String,
    pub confirmation: ConfirmationLevel,
}

pub fn plan_action(request: ActionRequest, settings: &ManagerSettings) -> ActionPlan {
    if requires_trust(&request.kind) && !is_trusted(&request, settings) {
        return blocked_plan(&request);
    }

    match request.kind {
        ActionKind::Reprompt => confirm_plan(&request, reprompt_detail(&request)),
        ActionKind::LaunchCodex => confirm_plan(&request, "Codexを対象プロジェクトで起動します。"),
        ActionKind::Interrupt => confirm_plan(&request, "実行中の作業へ中断要求を送ります。"),
        ActionKind::ExplainApproval => confirm_plan(
            &request,
            "承認が必要な操作の影響を確認します。yes/noは自動承認しません。",
        ),
        ActionKind::OpenEditor => confirm_plan(&request, "対象プロジェクトでエディタを開きます。"),
    }
}

impl ActionRequest {
    pub fn new(project_name: &str, project_path: Option<&str>, kind: ActionKind) -> Self {
        Self {
            project_name: project_name.to_string(),
            project_path: project_path.map(str::to_string),
            kind,
            prompt: None,
            pending_action: None,
        }
    }

    pub fn with_prompt(mut self, prompt: &str) -> Self {
        self.prompt = Some(prompt.to_string());
        self
    }

    pub fn with_pending_action(mut self, pending_action: &str) -> Self {
        self.pending_action = Some(pending_action.to_string());
        self
    }
}

fn requires_trust(kind: &ActionKind) -> bool {
    matches!(
        kind,
        ActionKind::Reprompt
            | ActionKind::LaunchCodex
            | ActionKind::Interrupt
            | ActionKind::OpenEditor
    )
}

fn is_trusted(request: &ActionRequest, settings: &ManagerSettings) -> bool {
    let Some(project_path) = &request.project_path else {
        return false;
    };

    settings
        .trusted_project_paths
        .iter()
        .any(|trusted_path| trusted_path == project_path)
}

fn blocked_plan(request: &ActionRequest) -> ActionPlan {
    ActionPlan {
        summary: format!("{}: 操作を停止", request.project_name),
        detail: "信頼済みプロジェクトに登録されていないため、外部操作は実行しません。".to_string(),
        confirmation: ConfirmationLevel::Blocked,
    }
}

fn confirm_plan(request: &ActionRequest, detail: impl Into<String>) -> ActionPlan {
    ActionPlan {
        summary: format!("{}: {}", request.project_name, action_label(&request.kind)),
        detail: detail.into(),
        confirmation: ConfirmationLevel::Confirm,
    }
}

fn reprompt_detail(request: &ActionRequest) -> String {
    request
        .prompt
        .clone()
        .unwrap_or_else(|| "現在の状況を要約して、次の手順を提案してください。".to_string())
}

fn action_label(kind: &ActionKind) -> &'static str {
    match kind {
        ActionKind::Reprompt => "再プロンプト",
        ActionKind::LaunchCodex => "Codex起動",
        ActionKind::Interrupt => "中断",
        ActionKind::ExplainApproval => "承認確認",
        ActionKind::OpenEditor => "エディタ起動",
    }
}
