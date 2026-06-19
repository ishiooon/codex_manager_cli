use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoragePaths {
    pub root: PathBuf,
    pub settings: PathBuf,
    pub projects: PathBuf,
    pub manager_log: PathBuf,
    pub conversation_log: PathBuf,
    pub snapshots: PathBuf,
}

pub fn storage_paths(base_dir: &Path) -> StoragePaths {
    let root = base_dir.join(".codex-manager");

    StoragePaths {
        settings: root.join("settings.toml"),
        projects: root.join("projects.toml"),
        manager_log: root.join("manager.log.jsonl"),
        conversation_log: root.join("conversation.log.jsonl"),
        snapshots: root.join("snapshots.jsonl"),
        root,
    }
}

pub fn ensure_storage(paths: &StoragePaths) -> std::io::Result<()> {
    // 管理用ディレクトリと初期ファイルを作成し、既存ファイルの手編集は残す。
    fs::create_dir_all(&paths.root)?;
    write_if_missing(&paths.settings, default_settings_text())?;
    write_if_missing(&paths.projects, "")?;
    write_if_missing(&paths.manager_log, "")?;
    write_if_missing(&paths.conversation_log, "")?;
    write_if_missing(&paths.snapshots, "")?;

    Ok(())
}

pub fn append_jsonl_line(path: &Path, line: &str) -> std::io::Result<()> {
    // 追跡ログを一イベント一行で末尾へ追加する。
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(line.trim_end_matches('\n').as_bytes())?;
    file.write_all(b"\n")
}

fn write_if_missing(path: &Path, content: &str) -> std::io::Result<()> {
    if path.exists() {
        return Ok(());
    }

    fs::write(path, content)
}

fn default_settings_text() -> &'static str {
    "global_mode = \"semi_auto\"\n\
suggestions_enabled = true\n\
conversation_logging_enabled = true\n\
backend_preference = \"history_only\"\n\
storage_root = \".codex-manager\"\n\
trusted_project_paths = []\n"
}
