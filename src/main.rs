use codex_manager_cli::{
    app_state::{create_app_state, AppOptions},
    process_scan::{scan_codex_processes, CodexProcess},
    session::{create_session_snapshot, BackendKind, SessionInput, SessionSnapshot, SessionStatus},
    ui::render_state_to_text,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    parse_options(&args)?;

    let sessions = current_sessions();
    let state = create_app_state(
        sessions,
        AppOptions {
            suggestions_enabled: true,
        },
    );
    let screen = render_state_to_text(&state, 120, 32)
        .map_err(|error| format!("failed to render TUI: {error}"))?;

    print!("{screen}");

    Ok(())
}

fn parse_options(args: &[String]) -> Result<(), String> {
    let mut once = false;

    for arg in args {
        match arg.as_str() {
            "--once" => once = true,
            "--no-color" => {
                // 現在の一回描画はANSIカラーを出さないため、互換用に明示的に受理する。
            }
            "--env=localdev" => {
                // ローカル開発用の明示フラグとして受理する。
            }
            value if value.starts_with("--env=") => {
                return Err("only --env=localdev is supported".to_string());
            }
            value => return Err(format!("unsupported option: {value}")),
        }
    }

    if !once {
        return Err("--once is required until interactive mode is implemented".to_string());
    }

    Ok(())
}

fn current_sessions() -> Vec<SessionSnapshot> {
    scan_codex_processes()
        .unwrap_or_default()
        .into_iter()
        .map(snapshot_from_process)
        .collect()
}

fn snapshot_from_process(process: CodexProcess) -> SessionSnapshot {
    create_session_snapshot(SessionInput {
        project_path: process.project_path,
        thread_id: None,
        pid: Some(process.pid),
        tty: Some(process.tty),
        backend: BackendKind::ExternalTty,
        status: SessionStatus::Running,
        latest_lines: vec![process.command],
        pending_action: None,
        last_updated: None,
    })
}
