use super::*;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("snpm_test_{}_{}", name, timestamp))
}

#[test]
fn test_catalog_overlay() {
    let dir = temp_dir("catalog_overlay");
    fs::create_dir_all(&dir).unwrap();

    let workspace_yaml = r#"
packages: []
catalog:
  react: "18.0.0"
  lodash: "4.0.0"
"#;
    fs::write(dir.join("snpm-workspace.yaml"), workspace_yaml).unwrap();

    let catalog_yaml = r#"
catalog:
  react: "17.0.0" # Should be ignored (workspace takes precedence)
  axios: "1.0.0"  # Should be added
"#;
    fs::write(dir.join("snpm-catalog.yaml"), catalog_yaml).unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    assert_eq!(
        workspace.config.catalog.get("react").map(|s| s.as_str()),
        Some("18.0.0")
    );
    assert_eq!(
        workspace.config.catalog.get("lodash").map(|s| s.as_str()),
        Some("4.0.0")
    );
    assert_eq!(
        workspace.config.catalog.get("axios").map(|s| s.as_str()),
        Some("1.0.0")
    );

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_package_json_workspaces_array() {
    let dir = temp_dir("pkg_json_workspaces_array");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(dir.join("packages/foo")).unwrap();

    fs::write(
        dir.join("package.json"),
        r#"{ "name": "my-monorepo", "workspaces": ["packages/*"] }"#,
    )
    .unwrap();
    fs::write(
        dir.join("packages/foo/package.json"),
        r#"{ "name": "foo", "version": "1.0.0" }"#,
    )
    .unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    assert_eq!(workspace.config.packages, vec!["packages/*"]);
    assert_eq!(workspace.projects.len(), 2);

    let names: Vec<_> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref())
        .collect();
    assert!(names.contains(&"my-monorepo"));
    assert!(names.contains(&"foo"));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_package_json_workspaces_object() {
    let dir = temp_dir("pkg_json_workspaces_object");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(dir.join("apps/bar")).unwrap();

    fs::write(
        dir.join("package.json"),
        r#"{ "name": "my-monorepo", "workspaces": { "packages": ["apps/*"] } }"#,
    )
    .unwrap();
    fs::write(
        dir.join("apps/bar/package.json"),
        r#"{ "name": "bar", "version": "2.0.0" }"#,
    )
    .unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    assert_eq!(workspace.config.packages, vec!["apps/*"]);
    assert_eq!(workspace.projects.len(), 2);

    let names: Vec<_> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref())
        .collect();
    assert!(names.contains(&"my-monorepo"));
    assert!(names.contains(&"bar"));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_combined_yaml_and_package_json_workspaces() {
    let dir = temp_dir("combined_workspaces");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(dir.join("packages/a")).unwrap();
    fs::create_dir_all(dir.join("apps/b")).unwrap();

    fs::write(
        dir.join("snpm-workspace.yaml"),
        "packages:\n  - \"packages/*\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{ "name": "my-monorepo", "workspaces": ["apps/*"] }"#,
    )
    .unwrap();
    fs::write(
        dir.join("packages/a/package.json"),
        r#"{ "name": "pkg-a" }"#,
    )
    .unwrap();
    fs::write(dir.join("apps/b/package.json"), r#"{ "name": "app-b" }"#).unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    assert!(
        workspace
            .config
            .packages
            .contains(&"packages/*".to_string())
    );
    assert!(workspace.config.packages.contains(&"apps/*".to_string()));
    assert_eq!(workspace.projects.len(), 3);

    let names: Vec<_> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref())
        .collect();
    assert!(names.contains(&"pkg-a"));
    assert!(names.contains(&"app-b"));
    assert!(names.contains(&"my-monorepo"));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_no_duplicate_patterns() {
    let dir = temp_dir("no_duplicate_patterns");
    fs::create_dir_all(&dir).unwrap();

    fs::write(
        dir.join("snpm-workspace.yaml"),
        "packages:\n  - \"packages/*\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{ "name": "my-monorepo", "workspaces": ["packages/*"] }"#,
    )
    .unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    assert_eq!(workspace.config.packages.len(), 1);
    assert_eq!(workspace.config.packages[0], "packages/*");

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_package_json_workspaces_object_with_catalog() {
    let dir = temp_dir("pkg_json_catalog");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(dir.join("packages/foo")).unwrap();

    fs::write(
        dir.join("package.json"),
        r#"{
            "name": "my-monorepo",
            "workspaces": {
                "packages": ["packages/*"],
                "catalog": {
                    "typescript": "^5.7.3",
                    "react": "^18.2.0"
                }
            }
        }"#,
    )
    .unwrap();
    fs::write(
        dir.join("packages/foo/package.json"),
        r#"{ "name": "foo", "version": "1.0.0" }"#,
    )
    .unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    assert_eq!(workspace.config.packages, vec!["packages/*"]);
    assert_eq!(
        workspace
            .config
            .catalog
            .get("typescript")
            .map(|s| s.as_str()),
        Some("^5.7.3")
    );
    assert_eq!(
        workspace.config.catalog.get("react").map(|s| s.as_str()),
        Some("^18.2.0")
    );
    assert_eq!(workspace.projects.len(), 2);

    let names: Vec<_> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref())
        .collect();
    assert!(names.contains(&"my-monorepo"));
    assert!(names.contains(&"foo"));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_yaml_catalog_takes_priority_over_package_json_catalog() {
    let dir = temp_dir("yaml_catalog_priority");
    fs::create_dir_all(&dir).unwrap();

    fs::write(
        dir.join("snpm-workspace.yaml"),
        "packages: []\ncatalog:\n  react: \"18.0.0\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{
            "name": "my-monorepo",
            "workspaces": {
                "packages": [],
                "catalog": {
                    "react": "^17.0.0",
                    "typescript": "^5.7.3"
                }
            }
        }"#,
    )
    .unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    assert_eq!(
        workspace.config.catalog.get("react").map(|s| s.as_str()),
        Some("18.0.0")
    );
    assert_eq!(
        workspace
            .config
            .catalog
            .get("typescript")
            .map(|s| s.as_str()),
        Some("^5.7.3")
    );

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn test_package_json_workspaces_object_with_named_catalogs() {
    let dir = temp_dir("pkg_json_named_catalogs");
    fs::create_dir_all(&dir).unwrap();

    fs::write(
        dir.join("package.json"),
        r#"{
            "name": "my-monorepo",
            "workspaces": {
                "packages": [],
                "catalogs": {
                    "build": {
                        "vite": "^5.0.0",
                        "esbuild": "^0.19.0"
                    }
                }
            }
        }"#,
    )
    .unwrap();

    let workspace = Workspace::discover(&dir).unwrap().unwrap();

    let build = workspace.config.catalogs.get("build").unwrap();
    assert_eq!(build.get("vite").map(|s| s.as_str()), Some("^5.0.0"));
    assert_eq!(build.get("esbuild").map(|s| s.as_str()), Some("^0.19.0"));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn settings_only_workspace_file_parses_without_packages() {
    // pnpm 10 writes a `pnpm-workspace.yaml` holding only settings - this is
    // exactly what `pnpm approve-builds` leaves behind - and it must not be
    // read as a malformed workspace.
    let dir = temp_dir("settings_only_workspace");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("pnpm-workspace.yaml"),
        "onlyBuiltDependencies:\n  - esbuild\n",
    )
    .unwrap();

    let config = super::config::read_config(&dir.join("pnpm-workspace.yaml")).unwrap();

    assert!(config.packages.is_empty());
    assert_eq!(config.only_built_dependencies, vec!["esbuild".to_string()]);
}

#[test]
fn workspace_file_overrides_and_patched_dependencies_are_parsed() {
    // pnpm 10 records both here rather than in the root manifest. Parsing them
    // and dropping them meant a security pin silently stopped applying.
    let dir = temp_dir("workspace_overrides");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("pnpm-workspace.yaml"),
        "overrides:\n  is-number: 7.0.0\npatchedDependencies:\n  is-odd@3.0.1: patches/is-odd.patch\n",
    )
    .unwrap();

    let config = super::config::read_config(&dir.join("pnpm-workspace.yaml")).unwrap();

    assert_eq!(
        config.overrides.get("is-number").map(String::as_str),
        Some("7.0.0")
    );
    assert_eq!(
        config
            .patched_dependencies
            .get("is-odd@3.0.1")
            .map(String::as_str),
        Some("patches/is-odd.patch")
    );
}

#[test]
fn workspace_globs_do_not_descend_into_node_modules() {
    // `packages/**` otherwise enumerates every installed dependency as a
    // workspace project as soon as anything has been installed.
    let dir = temp_dir("workspace_glob_node_modules");
    fs::create_dir_all(dir.join("packages/a/node_modules/sneaky")).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{"name":"root","version":"1.0.0"}"#,
    )
    .unwrap();
    fs::write(
        dir.join("pnpm-workspace.yaml"),
        "packages:\n  - \"packages/**\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("packages/a/package.json"),
        r#"{"name":"pkg-a","version":"1.0.0"}"#,
    )
    .unwrap();
    fs::write(
        dir.join("packages/a/node_modules/sneaky/package.json"),
        r#"{"name":"sneaky","version":"9.9.9"}"#,
    )
    .unwrap();

    let workspace = crate::Workspace::discover(&dir).unwrap().unwrap();
    let names: Vec<&str> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref())
        .collect();

    assert!(names.contains(&"pkg-a"), "{names:?}");
    assert!(!names.contains(&"sneaky"), "{names:?}");
}

#[test]
fn a_wildcard_does_not_match_dot_directories() {
    let dir = temp_dir("workspace_glob_dotdir");
    fs::create_dir_all(dir.join(".hidden-pkg")).unwrap();
    fs::create_dir_all(dir.join("visible")).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{"name":"root","version":"1.0.0"}"#,
    )
    .unwrap();
    fs::write(dir.join("pnpm-workspace.yaml"), "packages:\n  - \"*\"\n").unwrap();
    fs::write(
        dir.join(".hidden-pkg/package.json"),
        r#"{"name":"hidden","version":"1.0.0"}"#,
    )
    .unwrap();
    fs::write(
        dir.join("visible/package.json"),
        r#"{"name":"visible","version":"1.0.0"}"#,
    )
    .unwrap();

    let workspace = crate::Workspace::discover(&dir).unwrap().unwrap();
    let names: Vec<&str> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref())
        .collect();

    assert!(names.contains(&"visible"), "{names:?}");
    assert!(!names.contains(&"hidden"), "{names:?}");
}

#[test]
fn an_explicitly_listed_dot_directory_is_still_a_member() {
    // Only wildcards are restricted; naming the directory is an opt-in.
    let dir = temp_dir("workspace_glob_explicit_dotdir");
    fs::create_dir_all(dir.join(".hidden-pkg")).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{"name":"root","version":"1.0.0"}"#,
    )
    .unwrap();
    fs::write(
        dir.join("pnpm-workspace.yaml"),
        "packages:\n  - \".hidden-pkg\"\n",
    )
    .unwrap();
    fs::write(
        dir.join(".hidden-pkg/package.json"),
        r#"{"name":"hidden","version":"1.0.0"}"#,
    )
    .unwrap();

    let workspace = crate::Workspace::discover(&dir).unwrap().unwrap();
    let names: Vec<&str> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref())
        .collect();

    assert!(names.contains(&"hidden"), "{names:?}");
}

#[test]
fn the_tasks_section_is_parsed() {
    let dir = temp_dir("workspace_tasks");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("pnpm-workspace.yaml"),
        "packages:\n  - \"packages/*\"\ntasks:\n  build:\n    dependsOn: [\"^build\"]\n    concurrency: 4\n  lint:\n    dependsOn: []\n",
    )
    .unwrap();

    let config = super::config::read_config(&dir.join("pnpm-workspace.yaml")).unwrap();

    let build = config.tasks.get("build").unwrap();
    assert_eq!(build.concurrency, Some(4));
    assert_eq!(
        build.depends_on.as_deref(),
        Some(&["^build".to_string()][..])
    );

    // Present but with `dependsOn` omitted means "depends on nothing", which is
    // not the same as having no entry at all.
    let lint = config.tasks.get("lint").unwrap();
    assert_eq!(lint.depends_on.as_deref(), Some(&[][..]));
}

#[test]
fn a_task_with_no_entry_defaults_to_its_own_upstream_task() {
    use crate::workspace::types::TaskSettings;

    // The default that makes `build` wait for dependencies without anyone
    // writing it down.
    assert_eq!(
        TaskSettings::effective_depends_on(None, "build"),
        vec!["^build".to_string()]
    );
    // An entry that exists but omits `dependsOn` depends on nothing.
    assert!(TaskSettings::effective_depends_on(Some(&TaskSettings::default()), "build").is_empty());
}
