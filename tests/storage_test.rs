use codex_manager_cli::storage::{append_jsonl_line, ensure_storage, storage_paths};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn storage_paths_stay_inside_given_base_directory() {
    // 実ユーザーのホームディレクトリへ触れず、テスト用の基準ディレクトリ配下だけを使う。
    let base = unique_temp_dir("paths");
    let paths = storage_paths(&base);

    assert_eq!(paths.root, base.join(".codex-manager"));
    assert_eq!(paths.settings, paths.root.join("settings.toml"));
    assert_eq!(paths.projects, paths.root.join("projects.toml"));
    assert_eq!(paths.manager_log, paths.root.join("manager.log.jsonl"));
    assert_eq!(
        paths.conversation_log,
        paths.root.join("conversation.log.jsonl")
    );
    assert_eq!(paths.snapshots, paths.root.join("snapshots.jsonl"));
}

#[test]
fn ensure_storage_creates_default_files_without_overwriting_existing_content() {
    // 初期化は必要なファイルだけを作り、既存設定の手編集を残す。
    let base = unique_temp_dir("ensure");
    let paths = storage_paths(&base);
    fs::create_dir_all(&paths.root).expect("root can be prepared");
    fs::write(&paths.settings, "global_mode = \"auto_assist\"\n").expect("settings can be seeded");

    ensure_storage(&paths).expect("storage can be initialized");

    assert_eq!(
        fs::read_to_string(&paths.settings).expect("settings can be read"),
        "global_mode = \"auto_assist\"\n"
    );
    assert!(paths.projects.exists());
    assert!(paths.manager_log.exists());
    assert!(paths.conversation_log.exists());
    assert!(paths.snapshots.exists());
}

#[test]
fn append_jsonl_line_adds_trailing_newline_once() {
    // ログは一イベント一行で追記し、呼び出し側が改行を忘れても形式を保つ。
    let base = unique_temp_dir("append");
    let paths = storage_paths(&base);
    ensure_storage(&paths).expect("storage can be initialized");

    append_jsonl_line(&paths.manager_log, "{\"kind\":\"first\"}").expect("line can be appended");
    append_jsonl_line(&paths.manager_log, "{\"kind\":\"second\"}\n").expect("line can be appended");

    let log = fs::read_to_string(&paths.manager_log).expect("log can be read");
    assert_eq!(log, "{\"kind\":\"first\"}\n{\"kind\":\"second\"}\n");
}

fn unique_temp_dir(label: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "codex-manager-storage-{label}-{}",
        std::process::id()
    ));
    reset_dir(&path);
    path
}

fn reset_dir(path: &Path) {
    if path.exists() {
        fs::remove_dir_all(path).expect("old temp dir can be removed");
    }
    fs::create_dir_all(path).expect("temp dir can be created");
}
