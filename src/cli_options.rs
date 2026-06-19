/// 起動時に受け取ったオプションを、実行分岐で扱いやすい形にまとめる。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliOptions {
    pub once: bool,
    pub no_color: bool,
    pub data_dir: Option<String>,
    pub history_dir: Option<String>,
    pub settings_path: Option<String>,
}

/// CLI引数を検証し、通常起動と一回描画のどちらで動かすかを決める。
pub fn parse_cli_options(args: &[String]) -> Result<CliOptions, String> {
    let mut options = CliOptions {
        once: false,
        no_color: false,
        data_dir: None,
        history_dir: None,
        settings_path: None,
    };

    for arg in args {
        apply_option(arg, &mut options)?;
    }

    Ok(options)
}

fn apply_option(arg: &str, options: &mut CliOptions) -> Result<(), String> {
    match arg {
        "--once" => {
            options.once = true;
            Ok(())
        }
        "--no-color" => {
            options.no_color = true;
            Ok(())
        }
        "--env=localdev" => Ok(()),
        value if value.starts_with("--data-dir=") => {
            options.data_dir = option_value(value, "--data-dir=");
            Ok(())
        }
        value if value.starts_with("--history-dir=") => {
            options.history_dir = option_value(value, "--history-dir=");
            Ok(())
        }
        value if value.starts_with("--settings=") => {
            options.settings_path = option_value(value, "--settings=");
            Ok(())
        }
        value if value.starts_with("--env=") => Err("only --env=localdev is supported".to_string()),
        value => Err(format!("unsupported option: {value}")),
    }
}

fn option_value(value: &str, prefix: &str) -> Option<String> {
    value
        .strip_prefix(prefix)
        .filter(|path| !path.is_empty())
        .map(str::to_string)
}
