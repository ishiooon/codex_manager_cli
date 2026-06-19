use crate::command_plan::CommandPlan;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorLaunchRequest {
    pub project_path: String,
    pub trusted_project_paths: Vec<String>,
    pub editor_env: Option<String>,
}

pub fn build_editor_command(request: EditorLaunchRequest) -> Result<CommandPlan, String> {
    if !is_trusted(&request.project_path, &request.trusted_project_paths) {
        return Err("信頼済みプロジェクトだけエディタを起動できます。".to_string());
    }

    let parts = editor_parts(request.editor_env.as_deref());
    let (program, mut args) = parts
        .split_first()
        .map(|(program, args)| (program.clone(), args.to_vec()))
        .unwrap_or_else(|| ("nvim".to_string(), Vec::new()));
    args.push(".".to_string());

    Ok(CommandPlan::new(&program, args, Some(request.project_path)))
}

fn is_trusted(project_path: &str, trusted_project_paths: &[String]) -> bool {
    trusted_project_paths
        .iter()
        .any(|path| path == project_path)
}

fn editor_parts(editor_env: Option<&str>) -> Vec<String> {
    editor_env
        .unwrap_or("nvim")
        .split_whitespace()
        .map(str::to_string)
        .collect()
}
