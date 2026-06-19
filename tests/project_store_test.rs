use codex_manager_cli::project_store::{
    normalize_projects, parse_projects, render_projects, ProjectEntry,
};
use codex_manager_cli::settings::OperationMode;

#[test]
fn project_registry_deduplicates_by_path_with_latest_values() {
    // 同じパスの管理対象は一つにまとめ、後から登録した表示名とモードを採用する。
    let projects = normalize_projects(vec![
        ProjectEntry::new("/repo/api", "api", OperationMode::SemiAuto),
        ProjectEntry::new("/repo/api", "api-renamed", OperationMode::AutoAssist),
        ProjectEntry::new("/repo/web", "web", OperationMode::SemiAuto),
    ]);

    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0].name, "api-renamed");
    assert_eq!(projects[0].mode, OperationMode::AutoAssist);
    assert_eq!(projects[1].name, "web");
}

#[test]
fn project_registry_can_be_rendered_for_future_projects_file() {
    // projects.toml相当へ保存する前に、内容をテキストとして検証する。
    let projects = normalize_projects(vec![ProjectEntry::new(
        "/repo/api",
        "api",
        OperationMode::SemiAuto,
    )]);
    let rendered = render_projects(&projects);

    assert!(rendered.contains("[[projects]]"));
    assert!(rendered.contains("path = \"/repo/api\""));
    assert!(rendered.contains("name = \"api\""));
    assert!(rendered.contains("mode = \"semi_auto\""));
}

#[test]
fn project_registry_can_be_parsed_from_rendered_text() {
    // 保存済みprojects.toml相当の内容から、管理対象を起動時に復元する。
    let projects = parse_projects(
        r#"
[[projects]]
path = "/repo/api"
name = "api"
mode = "semi_auto"

[[projects]]
path = "/repo/web"
name = "web"
mode = "auto_assist"
"#,
    );

    assert_eq!(projects.len(), 2);
    assert_eq!(projects[0].path, "/repo/api");
    assert_eq!(projects[0].name, "api");
    assert_eq!(projects[0].mode, OperationMode::SemiAuto);
    assert_eq!(projects[1].path, "/repo/web");
    assert_eq!(projects[1].name, "web");
    assert_eq!(projects[1].mode, OperationMode::AutoAssist);
}
