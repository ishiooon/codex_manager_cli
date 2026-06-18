/// 起動時に受け取ったオプションを、実行分岐で扱いやすい形にまとめる。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CliOptions {
    pub once: bool,
    pub no_color: bool,
}

/// CLI引数を検証し、通常起動と一回描画のどちらで動かすかを決める。
pub fn parse_cli_options(args: &[String]) -> Result<CliOptions, String> {
    let mut options = CliOptions {
        once: false,
        no_color: false,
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
        value if value.starts_with("--env=") => Err("only --env=localdev is supported".to_string()),
        value => Err(format!("unsupported option: {value}")),
    }
}
