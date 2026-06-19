use crate::command_plan::CommandPlan;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CodexLaunchMode {
    Interactive,
    Exec(CodexPrompt),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodexPrompt {
    pub text: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CodexTransport {
    AppServer,
}

pub fn build_codex_command(
    project_path: &str,
    mode: CodexLaunchMode,
) -> Result<CommandPlan, String> {
    if project_path.trim().is_empty() {
        return Err("project path is required".to_string());
    }

    Ok(CommandPlan::new(
        "codex",
        codex_args(project_path, mode),
        Some(project_path.to_string()),
    ))
}

impl CodexPrompt {
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_string(),
        }
    }
}

impl CodexTransport {
    pub fn command_plan(&self) -> CommandPlan {
        match self {
            Self::AppServer => CommandPlan::new(
                "codex",
                vec![
                    "app-server".to_string(),
                    "--transport".to_string(),
                    "stdio".to_string(),
                ],
                None,
            ),
        }
    }
}

fn codex_args(project_path: &str, mode: CodexLaunchMode) -> Vec<String> {
    let mut args = vec!["--cd".to_string(), project_path.to_string()];

    if let CodexLaunchMode::Exec(prompt) = mode {
        args.push("exec".to_string());
        args.push(prompt.text);
    }

    args
}
