/// Codex Manager全体の運用モードを表す。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperationMode {
    SemiAuto,
    AutoAssist,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackendPreference {
    AppServer,
    ManagedPty,
    ExternalTty,
    HistoryOnly,
}

/// 起動時に読み込む設定値を、保存前に扱いやすい構造で持つ。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManagerSettings {
    pub global_mode: OperationMode,
    pub suggestions_enabled: bool,
    pub conversation_logging_enabled: bool,
    pub backend_preference: BackendPreference,
    pub storage_root: String,
    pub trusted_project_paths: Vec<String>,
}

pub fn default_settings() -> ManagerSettings {
    ManagerSettings {
        global_mode: OperationMode::SemiAuto,
        suggestions_enabled: true,
        conversation_logging_enabled: true,
        backend_preference: BackendPreference::HistoryOnly,
        storage_root: ".codex-manager".to_string(),
        trusted_project_paths: Vec::new(),
    }
}

pub fn render_settings(settings: &ManagerSettings) -> String {
    format!(
        "global_mode = \"{}\"\nsuggestions_enabled = {}\nconversation_logging_enabled = {}\nbackend_preference = \"{}\"\nstorage_root = \"{}\"\ntrusted_project_paths = [{}]\n",
        settings.global_mode.label(),
        settings.suggestions_enabled,
        settings.conversation_logging_enabled,
        settings.backend_preference.label(),
        escape_value(&settings.storage_root),
        render_string_list(&settings.trusted_project_paths)
    )
}

pub fn parse_settings(text: &str) -> ManagerSettings {
    let mut settings = default_settings();

    for line in text.lines().map(str::trim) {
        apply_setting_line(line, &mut settings);
    }

    settings
}

impl OperationMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::SemiAuto => "semi_auto",
            Self::AutoAssist => "auto_assist",
        }
    }

    pub fn from_label(label: &str) -> Self {
        match label {
            "auto_assist" => Self::AutoAssist,
            _ => Self::SemiAuto,
        }
    }
}

impl BackendPreference {
    pub fn label(&self) -> &'static str {
        match self {
            Self::AppServer => "app_server",
            Self::ManagedPty => "managed_pty",
            Self::ExternalTty => "external_tty",
            Self::HistoryOnly => "history_only",
        }
    }

    pub fn from_label(label: &str) -> Self {
        match label {
            "app_server" => Self::AppServer,
            "managed_pty" => Self::ManagedPty,
            "external_tty" => Self::ExternalTty,
            _ => Self::HistoryOnly,
        }
    }
}

fn apply_setting_line(line: &str, settings: &mut ManagerSettings) {
    let Some((key, value)) = key_value(line) else {
        return;
    };

    match key {
        "global_mode" => settings.global_mode = OperationMode::from_label(&quoted(value)),
        "suggestions_enabled" => settings.suggestions_enabled = value == "true",
        "conversation_logging_enabled" => settings.conversation_logging_enabled = value == "true",
        "backend_preference" => {
            settings.backend_preference = BackendPreference::from_label(&quoted(value));
        }
        "storage_root" => settings.storage_root = quoted(value),
        "trusted_project_paths" => settings.trusted_project_paths = parse_string_list(value),
        _ => {}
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

fn parse_string_list(value: &str) -> Vec<String> {
    value
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(quoted)
        .collect()
}

fn render_string_list(values: &[String]) -> String {
    values
        .iter()
        .map(|value| format!("\"{}\"", escape_value(value)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn escape_value(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
