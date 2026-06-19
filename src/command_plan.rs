use std::{
    path::Path,
    process::{Child, Command},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandPlan {
    pub program: String,
    pub args: Vec<String>,
    pub current_dir: Option<String>,
}

impl CommandPlan {
    pub fn new(program: &str, args: Vec<String>, current_dir: Option<String>) -> Self {
        Self {
            program: program.to_string(),
            args,
            current_dir,
        }
    }
}

pub fn spawn_command_plan(plan: &CommandPlan) -> std::io::Result<Child> {
    // 確認済みのコマンド計画だけを、シェルを経由せずに外部プロセスとして起動する。
    let mut command = Command::new(&plan.program);
    command.args(&plan.args);

    if let Some(current_dir) = &plan.current_dir {
        command.current_dir(Path::new(current_dir));
    }

    command.spawn()
}
