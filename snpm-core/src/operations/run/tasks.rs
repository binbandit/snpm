//! Dependency-ordered task scheduling across a workspace.
//!
//! `snpm run -r build` on its own runs `build` in every selected project in
//! whatever order the projects were listed. That is wrong whenever one project
//! consumes another's build output. The `tasks` section says what has to finish
//! first, and this schedules accordingly.
//!
//! The scheduling rule that matters: a task starts as soon as its own
//! dependencies are done. Grouping tasks into levels and waiting for each level
//! to drain would be simpler, but it makes every task wait for the slowest
//! unrelated task beside it, which is most of the benefit gone.

use super::filters::project_label;
use super::scripts::run_script;
use crate::console;
use crate::workspace::types::TaskSettings;
use crate::{Project, Result, SnpmConfig, SnpmError, Workspace};

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use tokio::task::JoinSet;

/// One unit of work: a script in a project.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TaskId {
    pub project: String,
    pub task: String,
}

impl std::fmt::Display for TaskId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}#{}", self.project, self.task)
    }
}

/// A task graph over the selected projects: every node plus what must finish
/// before it.
#[derive(Debug, Default)]
pub(crate) struct TaskGraph {
    pub nodes: BTreeMap<TaskId, BTreeSet<TaskId>>,
}

impl TaskGraph {
    /// Build the graph for `task` across `selected`.
    ///
    /// Only projects that actually declare the script become nodes. A project
    /// without it is not a barrier: making it one would stall everything
    /// downstream of a project that simply has nothing to do.
    pub(crate) fn build(workspace: &Workspace, selected: &[&Project], task: &str) -> Result<Self> {
        let selected_names: BTreeSet<&str> = selected
            .iter()
            .filter_map(|project| project.manifest.name.as_deref())
            .collect();
        let dependencies = workspace_dependencies(workspace, &selected_names);

        let mut nodes: BTreeMap<TaskId, BTreeSet<TaskId>> = BTreeMap::new();

        for project in selected {
            let Some(name) = project.manifest.name.as_deref() else {
                continue;
            };
            if !project.manifest.scripts.contains_key(task) {
                continue;
            }
            nodes.insert(
                TaskId {
                    project: name.to_string(),
                    task: task.to_string(),
                },
                BTreeSet::new(),
            );
        }

        let ids: Vec<TaskId> = nodes.keys().cloned().collect();
        for id in ids {
            let settings = workspace.config.tasks.get(&id.task);
            for entry in TaskSettings::effective_depends_on(settings, &id.task) {
                let Some(edge) = parse_depends_on_entry(&entry, &id) else {
                    return Err(SnpmError::WorkspaceConfig {
                        path: workspace.root.clone(),
                        reason: format!(
                            "tasks.{}.dependsOn contains an entry with no task name: {entry:?}",
                            id.task
                        ),
                    });
                };

                let required: Vec<TaskId> = match edge {
                    Edge::Upstream(upstream_task) => dependencies
                        .get(id.project.as_str())
                        .into_iter()
                        .flatten()
                        .map(|dependency| TaskId {
                            project: (*dependency).to_string(),
                            task: upstream_task.clone(),
                        })
                        .collect(),
                    Edge::SameProject(other_task) => vec![TaskId {
                        project: id.project.clone(),
                        task: other_task,
                    }],
                };

                for candidate in required {
                    // A dependency on a task nobody declares is satisfied
                    // already, so it is dropped rather than deadlocking.
                    if candidate != id && nodes.contains_key(&candidate) {
                        nodes.entry(id.clone()).or_default().insert(candidate);
                    }
                }
            }
        }

        let graph = Self { nodes };
        graph.reject_cycles()?;
        Ok(graph)
    }

    /// Tasks in an order where every task appears after everything it needs.
    ///
    /// The runner consumes the graph directly so it can overlap independent
    /// work; this exists to assert the ordering the graph encodes.
    #[cfg(test)]
    pub(crate) fn sequential_order(&self) -> Vec<TaskId> {
        let mut remaining = self.nodes.clone();
        let mut done: BTreeSet<TaskId> = BTreeSet::new();
        let mut order = Vec::new();

        while !remaining.is_empty() {
            let ready: Vec<TaskId> = remaining
                .iter()
                .filter(|(_, needs)| needs.iter().all(|need| done.contains(need)))
                .map(|(id, _)| id.clone())
                .collect();

            // `reject_cycles` already ran, so an empty ready set is impossible.
            for id in ready {
                remaining.remove(&id);
                done.insert(id.clone());
                order.push(id);
            }
        }

        order
    }

    /// Refuse a graph containing a cycle, naming the tasks involved.
    ///
    /// A cycle would otherwise surface as a scheduler that stops making
    /// progress with no explanation.
    fn reject_cycles(&self) -> Result<()> {
        let mut in_degree: BTreeMap<&TaskId, usize> = self
            .nodes
            .iter()
            .map(|(id, needs)| (id, needs.len()))
            .collect();

        let mut queue: VecDeque<&TaskId> = in_degree
            .iter()
            .filter(|(_, degree)| **degree == 0)
            .map(|(id, _)| *id)
            .collect();

        let mut settled = 0_usize;
        while let Some(done) = queue.pop_front() {
            settled += 1;
            for (id, needs) in &self.nodes {
                if needs.contains(done)
                    && let Some(degree) = in_degree.get_mut(id)
                {
                    *degree -= 1;
                    if *degree == 0 {
                        queue.push_back(id);
                    }
                }
            }
        }

        if settled == self.nodes.len() {
            return Ok(());
        }

        let stuck: Vec<String> = self
            .nodes
            .keys()
            .filter(|id| in_degree.get(id).is_some_and(|degree| *degree > 0))
            .map(ToString::to_string)
            .collect();

        Err(SnpmError::WorkspaceConfig {
            path: std::path::PathBuf::from("pnpm-workspace.yaml"),
            reason: format!("tasks form a dependency cycle: {}", stuck.join(", ")),
        })
    }
}

/// Run every task in `graph`, starting each one as soon as its own
/// dependencies have finished.
///
/// `concurrency` caps how many run at once. Tasks are not grouped into levels:
/// waiting for a whole level to drain would make every task wait for the
/// slowest unrelated task beside it.
pub(crate) async fn run_task_graph(
    config: &SnpmConfig,
    workspace: &Workspace,
    graph: &TaskGraph,
    task: &str,
    args: &[String],
    concurrency: usize,
) -> Result<()> {
    let projects: BTreeMap<&str, &Project> = workspace
        .projects
        .iter()
        .filter_map(|project| project.manifest.name.as_deref().map(|name| (name, project)))
        .collect();

    let mut pending: BTreeMap<TaskId, BTreeSet<TaskId>> = graph.nodes.clone();
    let mut running: JoinSet<(TaskId, Result<()>)> = JoinSet::new();
    let mut finished: BTreeSet<TaskId> = BTreeSet::new();
    let limit = concurrency.max(1);

    while !pending.is_empty() || !running.is_empty() {
        // Start everything whose dependencies are already satisfied, up to the
        // limit. This is the no-barrier part: readiness is per task, not per
        // level.
        loop {
            if running.len() >= limit {
                break;
            }
            let Some(id) = pending
                .iter()
                .find(|(_, needs)| needs.iter().all(|need| finished.contains(need)))
                .map(|(id, _)| id.clone())
            else {
                break;
            };
            pending.remove(&id);

            let Some(project) = projects.get(id.project.as_str()).copied() else {
                continue;
            };

            // Each member may pin its own Node, and the pin may need
            // downloading, so this stays on the async side.
            crate::node::exec::prepare_node_for_project(config, &project.root).await?;

            console::info(&format!("{} {}", project_label(project), task));

            let project = project.clone();
            let script = task.to_string();
            let args = args.to_vec();
            let started = id.clone();
            running.spawn_blocking(move || {
                let result = run_script(&project, &script, &args);
                (started, result)
            });
        }

        let Some(joined) = running.join_next().await else {
            // Nothing running and nothing startable: `reject_cycles` rules this
            // out, so treat it as done rather than spinning.
            break;
        };

        let (id, result) = joined.map_err(|error| SnpmError::TaskJoin {
            reason: error.to_string(),
        })?;
        // A failure stops the run: everything downstream was going to consume
        // output this task never produced.
        result?;
        finished.insert(id);
    }

    Ok(())
}

/// How many tasks may run at once: the task's own setting when it has one,
/// otherwise one per core.
pub(crate) fn task_concurrency(workspace: &Workspace, task: &str) -> usize {
    workspace
        .config
        .tasks
        .get(task)
        .and_then(|settings| settings.concurrency)
        .filter(|value| *value > 0)
        .unwrap_or_else(|| {
            std::thread::available_parallelism()
                .map(|value| value.get())
                .unwrap_or(1)
        })
}

enum Edge {
    /// `^name`: the task in each of this project's workspace dependencies.
    Upstream(String),
    /// `name`: the task in the same project.
    SameProject(String),
}

fn parse_depends_on_entry(entry: &str, _id: &TaskId) -> Option<Edge> {
    let entry = entry.trim();
    match entry.strip_prefix('^') {
        Some(rest) if !rest.is_empty() => Some(Edge::Upstream(rest.to_string())),
        Some(_) => None,
        None if !entry.is_empty() => Some(Edge::SameProject(entry.to_string())),
        None => None,
    }
}

/// Which selected projects each selected project depends on.
///
/// Only edges between selected projects matter: a dependency outside the
/// selection has nothing scheduled for it, so it cannot be waited on.
fn workspace_dependencies<'a>(
    workspace: &'a Workspace,
    selected: &BTreeSet<&'a str>,
) -> BTreeMap<&'a str, BTreeSet<&'a str>> {
    let mut edges: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();

    for project in &workspace.projects {
        let Some(name) = project.manifest.name.as_deref() else {
            continue;
        };
        if !selected.contains(name) {
            continue;
        }

        let manifest = &project.manifest;
        let declared = manifest
            .dependencies
            .keys()
            .chain(manifest.dev_dependencies.keys())
            .chain(manifest.optional_dependencies.keys());

        for dependency in declared {
            if let Some(dependency) = selected.get(dependency.as_str()) {
                edges.entry(name).or_default().insert(dependency);
            }
        }
    }

    edges
}

#[cfg(test)]
mod tests;
