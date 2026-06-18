use std::process::Command;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CodexProcess {
    pub pid: u32,
    pub tty: String,
    pub command: String,
    pub project_path: Option<String>,
}

pub fn parse_codex_processes(ps_output: &str) -> Vec<CodexProcess> {
    ps_output
        .lines()
        .filter_map(parse_ps_row)
        .filter(|process| is_codex_command(&process.command))
        .collect()
}

pub fn scan_codex_processes() -> std::io::Result<Vec<CodexProcess>> {
    // OSのプロセス一覧を読み取り、現在動いているCodex CLI候補を取得する。
    let output = Command::new("ps")
        .args(["-axo", "pid=,tty=,command="])
        .output()?;
    let text = String::from_utf8_lossy(&output.stdout);

    Ok(parse_codex_processes(&text))
}

fn parse_ps_row(row: &str) -> Option<CodexProcess> {
    let trimmed = row.trim();
    let (pid_text, rest) = take_field(trimmed)?;
    let (tty_text, command_text) = take_field(rest.trim_start())?;
    let pid = pid_text.parse::<u32>().ok()?;
    let tty = tty_text.to_string();
    let command = command_text.trim().to_string();
    let project_path = project_path_from_command(&command);

    Some(CodexProcess {
        pid,
        tty,
        command,
        project_path,
    })
}

fn take_field(text: &str) -> Option<(&str, &str)> {
    let index = text.find(char::is_whitespace)?;
    let field = &text[..index];
    let rest = &text[index..];

    if field.is_empty() {
        return None;
    }

    Some((field, rest))
}

fn is_codex_command(command: &str) -> bool {
    let Some(program) = command.split_whitespace().next() else {
        return false;
    };
    let program_name = program.rsplit('/').next().unwrap_or(program);

    program_name == "codex"
}

fn project_path_from_command(command: &str) -> Option<String> {
    let mut parts = command.split_whitespace();

    while let Some(part) = parts.next() {
        if part == "--cd" {
            return parts.next().map(str::to_string);
        }
    }

    None
}
