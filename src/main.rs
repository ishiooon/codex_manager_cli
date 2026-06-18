use codex_manager_cli::{
    app_state::{create_app_state, AppOptions},
    cli_options::parse_cli_options,
    discovery::current_sessions,
    terminal_runtime::run_interactive,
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
    let options = parse_cli_options(&args)?;

    if !options.once {
        return run_interactive();
    }

    print_once_screen()
}

fn print_once_screen() -> Result<(), String> {
    let sessions = current_sessions();
    let state = create_app_state(
        sessions,
        AppOptions {
            suggestions_enabled: true,
        },
    );
    let screen = render_state_to_text(&state, 120, 32)
        .map_err(|error| format!("failed to render TUI: {error}"))?;

    // 一回描画モードでは、テストやログで扱いやすいプレーンテキストだけを標準出力へ書く。
    print!("{screen}");

    Ok(())
}
