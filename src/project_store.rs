use crate::settings::OperationMode;

/// 管理対象として保存するプロジェクトの最小情報を持つ。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectEntry {
    pub path: String,
    pub name: String,
    pub mode: OperationMode,
}

pub fn normalize_projects(projects: Vec<ProjectEntry>) -> Vec<ProjectEntry> {
    projects.into_iter().fold(Vec::new(), upsert_project)
}

pub fn render_projects(projects: &[ProjectEntry]) -> String {
    projects.iter().map(render_project).collect::<String>()
}

impl ProjectEntry {
    pub fn new(path: &str, name: &str, mode: OperationMode) -> Self {
        Self {
            path: path.to_string(),
            name: name.to_string(),
            mode,
        }
    }
}

fn upsert_project(mut projects: Vec<ProjectEntry>, next: ProjectEntry) -> Vec<ProjectEntry> {
    if let Some(current) = projects
        .iter_mut()
        .find(|project| project.path == next.path)
    {
        *current = next;
        return projects;
    }

    projects.push(next);
    projects
}

fn render_project(project: &ProjectEntry) -> String {
    format!(
        "[[projects]]\npath = \"{}\"\nname = \"{}\"\nmode = \"{}\"\n\n",
        escape_value(&project.path),
        escape_value(&project.name),
        project.mode.label()
    )
}

fn escape_value(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
