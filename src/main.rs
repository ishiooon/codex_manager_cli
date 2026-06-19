use codex_manager_cli::{
    app_state::{create_app_state, AppOptions},
    cli_options::{parse_cli_options, CliOptions},
    codex_history::read_history_dir,
    discovery::{current_sessions, merge_discovered_sessions},
    settings::{default_settings, parse_settings, ManagerSettings},
    terminal_runtime::run_interactive,
    ui::render_state_to_text,
};
use std::{fs, path::Path};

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

    print_once_screen(&options)
}

fn print_once_screen(options: &CliOptions) -> Result<(), String> {
    let settings = load_settings(options)?;
    let sessions = load_sessions(options)?;
    let state = create_app_state(
        sessions,
        AppOptions {
            suggestions_enabled: settings.suggestions_enabled,
        },
    );
    let screen = render_state_to_text(&state, 120, 32)
        .map_err(|error| format!("failed to render TUI: {error}"))?;

    // 一回描画モードでは、テストやログで扱いやすいプレーンテキストだけを標準出力へ書く。
    print!("{screen}");

    Ok(())
}

fn load_sessions(
    options: &CliOptions,
) -> Result<Vec<codex_manager_cli::session::SessionSnapshot>, String> {
    let process_sessions = current_sessions();
    let Some(history_dir) = &options.history_dir else {
        return Ok(process_sessions);
    };
    let history_sessions = read_history_dir(Path::new(history_dir))
        .map_err(|error| format!("failed to read history dir: {error}"))?;

    Ok(merge_discovered_sessions(
        process_sessions,
        history_sessions,
    ))
}

fn load_settings(options: &CliOptions) -> Result<ManagerSettings, String> {
    if let Some(settings_path) = &options.settings_path {
        return read_settings_file(settings_path);
    }

    let Some(data_dir) = &options.data_dir else {
        return Ok(default_settings());
    };
    let settings_path = Path::new(data_dir)
        .join(".codex-manager")
        .join("settings.toml");

    if settings_path.exists() {
        read_settings_file(&settings_path.to_string_lossy())
    } else {
        Ok(default_settings())
    }
}

fn read_settings_file(path: &str) -> Result<ManagerSettings, String> {
    // 明示された設定ファイルだけを読み、存在しない保存領域の初期化は行わない。
    let text = fs::read_to_string(path)
        .map_err(|error| format!("failed to read settings file: {error}"))?;
    Ok(parse_settings(&text))
}
