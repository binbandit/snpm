use super::{TaskGraph, TaskId};
use crate::project::Manifest;
use crate::workspace::types::{TaskSettings, WorkspaceConfig};
use crate::{Project, Workspace};

use std::collections::BTreeMap;
use std::path::PathBuf;

fn project(name: &str, deps: &[&str], scripts: &[&str]) -> Project {
    Project {
        root: PathBuf::from(format!("/ws/{name}")),
        manifest_path: PathBuf::from(format!("/ws/{name}/package.json")),
        manifest: Manifest {
            name: Some(name.to_string()),
            version: Some("1.0.0".to_string()),
            dependencies: deps
                .iter()
                .map(|dep| (dep.to_string(), "workspace:*".to_string()))
                .collect(),
            scripts: scripts
                .iter()
                .map(|script| (script.to_string(), "true".to_string()))
                .collect(),
            ..Manifest::default()
        },
    }
}

fn workspace(projects: Vec<Project>, tasks: BTreeMap<String, TaskSettings>) -> Workspace {
    Workspace {
        root: PathBuf::from("/ws"),
        projects,
        config: WorkspaceConfig {
            tasks,
            ..WorkspaceConfig::default()
        },
    }
}

fn id(project: &str, task: &str) -> TaskId {
    TaskId {
        project: project.to_string(),
        task: task.to_string(),
    }
}

#[test]
fn an_undeclared_task_waits_for_its_upstream_copies() {
    // No `tasks` section at all: `build` still defaults to `^build`.
    let projects = vec![
        project("app", &["lib"], &["build"]),
        project("lib", &[], &["build"]),
    ];
    let ws = workspace(projects, BTreeMap::new());
    let selected: Vec<&Project> = ws.projects.iter().collect();

    let graph = TaskGraph::build(&ws, &selected, "build").unwrap();

    assert_eq!(
        graph.nodes[&id("app", "build")],
        [id("lib", "build")].into()
    );
    assert!(graph.nodes[&id("lib", "build")].is_empty());
    assert_eq!(
        graph.sequential_order(),
        vec![id("lib", "build"), id("app", "build")]
    );
}

#[test]
fn an_empty_depends_on_lets_everything_start_at_once() {
    let projects = vec![
        project("app", &["lib"], &["lint"]),
        project("lib", &[], &["lint"]),
    ];
    let tasks = BTreeMap::from([(
        "lint".to_string(),
        TaskSettings {
            depends_on: Some(Vec::new()),
            ..TaskSettings::default()
        },
    )]);
    let ws = workspace(projects, tasks);
    let selected: Vec<&Project> = ws.projects.iter().collect();

    let graph = TaskGraph::build(&ws, &selected, "lint").unwrap();

    assert!(graph.nodes.values().all(|needs| needs.is_empty()));
}

#[test]
fn a_project_without_the_script_does_not_block_its_dependents() {
    // `middle` has no `build`, so `app` waits on nothing through it.
    let projects = vec![
        project("app", &["middle"], &["build"]),
        project("middle", &["lib"], &[]),
        project("lib", &[], &["build"]),
    ];
    let ws = workspace(projects, BTreeMap::new());
    let selected: Vec<&Project> = ws.projects.iter().collect();

    let graph = TaskGraph::build(&ws, &selected, "build").unwrap();

    assert!(!graph.nodes.contains_key(&id("middle", "build")));
    assert!(graph.nodes[&id("app", "build")].is_empty());
}

#[test]
fn a_cycle_is_reported_with_the_tasks_involved() {
    let projects = vec![
        project("a", &["b"], &["build"]),
        project("b", &["a"], &["build"]),
    ];
    let ws = workspace(projects, BTreeMap::new());
    let selected: Vec<&Project> = ws.projects.iter().collect();

    let error = TaskGraph::build(&ws, &selected, "build")
        .unwrap_err()
        .to_string();

    assert!(error.contains("cycle"), "{error}");
    assert!(error.contains("a#build"), "{error}");
    assert!(error.contains("b#build"), "{error}");
}

#[test]
fn independent_projects_have_no_ordering_between_them() {
    let projects = vec![
        project("one", &[], &["build"]),
        project("two", &[], &["build"]),
        project("three", &[], &["build"]),
    ];
    let ws = workspace(projects, BTreeMap::new());
    let selected: Vec<&Project> = ws.projects.iter().collect();

    let graph = TaskGraph::build(&ws, &selected, "build").unwrap();

    assert_eq!(graph.nodes.len(), 3);
    assert!(
        graph.nodes.values().all(|needs| needs.is_empty()),
        "independent projects must not wait on each other"
    );
}
