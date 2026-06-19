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

pub fn parse_projects(text: &str) -> Vec<ProjectEntry> {
    let mut projects = Vec::new();
    let mut current: Option<ProjectEntryBuilder> = None;

    for line in text.lines().map(str::trim) {
        apply_project_line(line, &mut current, &mut projects);
    }

    push_project(&mut current, &mut projects);
    normalize_projects(projects)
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

fn apply_project_line(
    line: &str,
    current: &mut Option<ProjectEntryBuilder>,
    projects: &mut Vec<ProjectEntry>,
) {
    if line == "[[projects]]" {
        push_project(current, projects);
        *current = Some(ProjectEntryBuilder::default());
        return;
    }

    let Some((key, value)) = key_value(line) else {
        return;
    };
    let builder = current.get_or_insert_with(ProjectEntryBuilder::default);

    match key {
        "path" => builder.path = quoted(value),
        "name" => builder.name = quoted(value),
        "mode" => builder.mode = OperationMode::from_label(&quoted(value)),
        _ => {}
    }
}

fn push_project(current: &mut Option<ProjectEntryBuilder>, projects: &mut Vec<ProjectEntry>) {
    let Some(builder) = current.take() else {
        return;
    };

    if builder.path.is_empty() {
        return;
    }

    projects.push(ProjectEntry {
        name: builder.name,
        path: builder.path,
        mode: builder.mode,
    });
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ProjectEntryBuilder {
    path: String,
    name: String,
    mode: OperationMode,
}

impl Default for ProjectEntryBuilder {
    fn default() -> Self {
        Self {
            path: String::new(),
            name: String::new(),
            mode: OperationMode::SemiAuto,
        }
    }
}

fn key_value(line: &str) -> Option<(&str, &str)> {
    if line.is_empty() || line.starts_with('#') {
        return None;
    }

    let (key, value) = line.split_once('=')?;
    Some((key.trim(), value.trim()))
}

fn quoted(value: &str) -> String {
    value.trim_matches('"').to_string()
}

fn escape_value(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
