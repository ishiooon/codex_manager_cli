/// Codex Manager全体の運用モードを表す。
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperationMode {
    SemiAuto,
    AutoAssist,
}

/// 起動時に読み込む設定値を、保存前に扱いやすい構造で持つ。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManagerSettings {
    pub global_mode: OperationMode,
    pub suggestions_enabled: bool,
}

pub fn default_settings() -> ManagerSettings {
    ManagerSettings {
        global_mode: OperationMode::SemiAuto,
        suggestions_enabled: true,
    }
}

pub fn render_settings(settings: &ManagerSettings) -> String {
    format!(
        "global_mode = \"{}\"\nsuggestions_enabled = {}\n",
        settings.global_mode.label(),
        settings.suggestions_enabled
    )
}

impl OperationMode {
    pub fn label(&self) -> &'static str {
        match self {
            Self::SemiAuto => "semi_auto",
            Self::AutoAssist => "auto_assist",
        }
    }
}
