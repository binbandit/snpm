use super::{detect_workspace_scenario_early, validate_lockfile_matches_manifest};
use crate::lockfile;
use crate::operations::install::utils::{FrozenLockfileMode, write_graph_snapshot};
use crate::project::Manifest;
use crate::resolve::{PackageId, ResolutionGraph, ResolutionRoot, ResolvedPackage, RootDependency};
use crate::workspace::types::WorkspaceConfig;
use crate::{SnpmConfig, Workspace};

use std::collections::BTreeMap;
use std::path::Path;
use tempfile::tempdir;

use super::super::super::utils::InstallScenario;

#[test]
fn validate_lockfile_matches_returns_cold_on_mismatch() {
    let lockfile = lockfile::Lockfile {
        version: 1,
        root: lockfile::LockRoot {
            dependencies: BTreeMap::from([(
                "a".to_string(),
                lockfile::LockRootDependency {
                    requested: "^1.0.0".to_string(),
                    package: None,
                    version: Some("1.0.0".to_string()),
                    optional: false,
                },
            )]),
        },
        packages: BTreeMap::new(),
    };

    let required = BTreeMap::from([("b".to_string(), "^2.0.0".to_string())]);
    let (scenario, _) = validate_lockfile_matches_manifest(
        FrozenLockfileMode::Prefer,
        std::path::Path::new("snpm-lock.yaml"),
        false,
        InstallScenario::WarmLinkOnly,
        Some(lockfile),
        &required,
        &BTreeMap::new(),
        true,
    )
    .expect("frozen lockfile should not fail in prefer mode");

    assert_eq!(scenario, InstallScenario::Cold);
}

#[test]
fn validate_lockfile_matches_preserves_scenario_on_match() {
    let lockfile = lockfile::Lockfile {
        version: 1,
        root: lockfile::LockRoot {
            dependencies: BTreeMap::from([(
                "a".to_string(),
                lockfile::LockRootDependency {
                    requested: "^1.0.0".to_string(),
                    package: None,
                    version: Some("1.0.0".to_string()),
                    optional: false,
                },
            )]),
        },
        packages: BTreeMap::new(),
    };

    let required = BTreeMap::from([("a".to_string(), "^1.0.0".to_string())]);
    let (scenario, _) = validate_lockfile_matches_manifest(
        FrozenLockfileMode::Prefer,
        std::path::Path::new("snpm-lock.yaml"),
        false,
        InstallScenario::WarmLinkOnly,
        Some(lockfile),
        &required,
        &BTreeMap::new(),
        true,
    )
    .expect("frozen lockfile should not fail in prefer mode");

    assert_eq!(scenario, InstallScenario::WarmLinkOnly);
}

#[test]
fn validate_lockfile_matches_fix_mode_rewrites_to_cold_on_root_mismatch() {
    let lockfile = lockfile::Lockfile {
        version: 1,
        root: lockfile::LockRoot {
            dependencies: BTreeMap::from([(
                "a".to_string(),
                lockfile::LockRootDependency {
                    requested: "^1.0.0".to_string(),
                    package: None,
                    version: Some("1.0.0".to_string()),
                    optional: false,
                },
            )]),
        },
        packages: BTreeMap::new(),
    };

    let required = BTreeMap::from([("b".to_string(), "^2.0.0".to_string())]);
    let (scenario, _) = validate_lockfile_matches_manifest(
        FrozenLockfileMode::Fix,
        std::path::Path::new("snpm-lock.yaml"),
        false,
        InstallScenario::WarmLinkOnly,
        Some(lockfile),
        &required,
        &BTreeMap::new(),
        true,
    )
    .expect("fix mode should preserve lockfile validation and force cold resolution");

    assert_eq!(scenario, InstallScenario::Cold);
}

#[test]
fn validate_lockfile_matches_frozen_mode_with_strict_missing_lockfile_errors() {
    let error = validate_lockfile_matches_manifest(
        FrozenLockfileMode::Frozen,
        std::path::Path::new("snpm-lock.yaml"),
        true,
        InstallScenario::Cold,
        None,
        &BTreeMap::new(),
        &BTreeMap::new(),
        false,
    )
    .expect_err("frozen mode requires lockfile when strict flag is enabled");

    assert!(
        error
            .to_string()
            .contains("frozen-lockfile requested but lockfile could not be read")
    );
}

fn make_config() -> SnpmConfig {
    SnpmConfig::for_tests()
}

fn make_workspace(root: &Path) -> Workspace {
    Workspace {
        root: root.to_path_buf(),
        projects: vec![crate::Project {
            root: root.to_path_buf(),
            manifest_path: root.join("package.json"),
            manifest: Manifest {
                name: Some("workspace-root".to_string()),
                version: Some("1.0.0".to_string()),
                dependencies: BTreeMap::from([("dep".to_string(), "^1.0.0".to_string())]),
                ..Manifest::default()
            },
        }],
        config: WorkspaceConfig {
            tasks: Default::default(),
            overrides: Default::default(),
            patched_dependencies: Default::default(),
            packages: Vec::new(),
            catalog: BTreeMap::new(),
            catalogs: BTreeMap::new(),
            only_built_dependencies: Vec::new(),
            ignored_built_dependencies: Vec::new(),
            disable_global_virtual_store_for_packages: None,
            hoisting: None,
        },
    }
}

fn make_graph() -> ResolutionGraph {
    let id = PackageId {
        name: "dep".to_string(),
        version: "1.0.0".to_string(),
    };

    ResolutionGraph {
        root: ResolutionRoot {
            dependencies: BTreeMap::from([(
                "dep".to_string(),
                RootDependency {
                    requested: "^1.0.0".to_string(),
                    resolved: id.clone(),
                },
            )]),
        },
        packages: BTreeMap::from([(
            id.clone(),
            ResolvedPackage {
                optional_dependencies: Default::default(),
                platform: Default::default(),
                id,
                tarball: "https://example.com/dep.tgz".to_string(),
                integrity: None,
                dependencies: BTreeMap::new(),
                peer_dependencies: BTreeMap::new(),
                bundled_dependencies: None,
                has_bin: false,
                bin: None,
            },
        )]),
    }
}

#[test]
fn detect_workspace_scenario_early_uses_graph_snapshot_before_parsing_lockfile() {
    let dir = tempdir().unwrap();
    let workspace = make_workspace(dir.path());
    let lockfile_path = dir.path().join("snpm-lock.yaml");
    std::fs::write(dir.path().join("package.json"), "{}").unwrap();
    std::fs::write(&lockfile_path, "definitely: [not valid yaml").unwrap();

    let required = BTreeMap::from([("dep".to_string(), "^1.0.0".to_string())]);
    write_graph_snapshot(
        dir.path(),
        &lockfile_path,
        &required,
        &BTreeMap::new(),
        &make_graph(),
    )
    .unwrap();

    let detected = detect_workspace_scenario_early(
        &workspace,
        &lockfile_path,
        None,
        &make_config(),
        FrozenLockfileMode::Prefer,
        false,
        false,
        &required,
        &BTreeMap::new(),
    );

    assert_eq!(detected.scenario, InstallScenario::WarmPartialCache);
    assert!(detected.graph.is_some());
    assert!(detected.existing_lockfile.is_none());
    assert!(detected.lockfile_checked);
}
