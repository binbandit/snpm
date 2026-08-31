use super::filters::{format_filters, project_label, select_workspace_projects};
use super::process::{build_path, join_args, make_command};
use crate::{Project, Result, SnpmConfig, SnpmError, Workspace, console};

pub fn run_script(project: &Project, script: &str, args: &[String]) -> Result<()> {
    run_script_with_node(project, script, args, None)
}

/// Like [`run_script`], but with an explicit Node `bin/` directory to
/// prepend to PATH (used by `snpm node run`). Passing it as a parameter
/// avoids mutating process-wide env vars from a multi-threaded runtime.
pub fn run_script_with_node(
    project: &Project,
    script: &str,
    args: &[String],
    node_bin_dir: Option<&std::path::Path>,
) -> Result<()> {
    let scripts = &project.manifest.scripts;

    if !scripts.contains_key(script) {
        return Err(SnpmError::ScriptMissing {
            name: script.to_string(),
        });
    }

    let pre_name = format!("pre{}", script);
    if scripts.contains_key(&pre_name) {
        run_single_script(project, &pre_name, &[], node_bin_dir)?;
    }

    run_single_script(project, script, args, node_bin_dir)?;

    let post_name = format!("post{}", script);
    if scripts.contains_key(&post_name) {
        run_single_script(project, &post_name, &[], node_bin_dir)?;
    }

    Ok(())
}

pub async fn run_workspace_scripts(
    config: &SnpmConfig,
    workspace: &Workspace,
    script: &str,
    filters: &[String],
    filter_prods: &[String],
    args: &[String],
) -> Result<()> {
    let filter_label = format_filters(filters, filter_prods);
    let mut any_ran = false;

    let matched_projects = select_workspace_projects(workspace, filters, filter_prods)?;
    if matched_projects.is_empty() {
        return Err(SnpmError::NoWorkspaceSelection {
            filters: filter_label,
        });
    }
    if matched_projects.len() > 1 {
        console::info(&format!(
            "run '{}' in {} workspace(s) matching {}",
            script,
            matched_projects.len(),
            filter_label
        ));
    }

    // A `tasks` section means the run is ordered and may overlap; without one
    // the historic sequential pass is kept, so nothing changes for a workspace
    // that never opted in.
    if !workspace.config.tasks.is_empty() {
        let graph = super::tasks::TaskGraph::build(workspace, &matched_projects, script)?;
        if graph.nodes.is_empty() {
            return Err(SnpmError::ScriptMissing {
                name: script.to_string(),
            });
        }

        let concurrency = super::tasks::task_concurrency(workspace, script);
        return super::tasks::run_task_graph(config, workspace, &graph, script, args, concurrency)
            .await;
    }

    for project in matched_projects {
        let name = project_label(project);

        if !project.manifest.scripts.contains_key(script) {
            continue;
        }

        any_ran = true;
        println!("\n{}", name);
        // Each member may pin its own Node (pin discovery walks up from
        // the member root, so this also covers a workspace-root pin);
        // the sync PATH construction below can only match installed
        // versions, so missing pins are downloaded here.
        crate::node::exec::prepare_node_for_project(config, &project.root).await?;
        run_script(project, script, args)?;
    }

    if !any_ran {
        return Err(SnpmError::ScriptMissing {
            name: script.to_string(),
        });
    }

    Ok(())
}

fn run_single_script(
    project: &Project,
    script: &str,
    args: &[String],
    node_bin_dir: Option<&std::path::Path>,
) -> Result<()> {
    let scripts = &project.manifest.scripts;
    let base = scripts
        .get(script)
        .ok_or_else(|| SnpmError::ScriptMissing {
            name: script.to_string(),
        })?;

    let mut command_text = base.clone();

    if !args.is_empty() {
        let extra = join_args(args);
        if !command_text.is_empty() {
            command_text.push(' ');
        }
        command_text.push_str(&extra);
    }

    console::info(&command_text);

    let mut command = make_command(&command_text);
    command.current_dir(&project.root);

    let bin_dir = project.root.join("node_modules").join(".bin");
    let path_value = build_path(bin_dir, script, &project.root, node_bin_dir)?;
    command.env("PATH", path_value);
    crate::script_env::apply(
        &mut command,
        &project.root,
        project.manifest.name.as_deref(),
        project.manifest.version.as_deref(),
        script,
    );

    // An explicit Node override (`snpm node run <version> <script>`) must
    // reach nested snpm invocations inside the script, or they would
    // rediscover the project pin and switch Node back. Set it on the
    // child only — mutating this process's env is unsound under the
    // multi-threaded runtime.
    if let Some(node_dir) = node_bin_dir {
        command.env(crate::node::exec::BIN_OVERRIDE_ENV, node_dir);
    }

    let status = command.status().map_err(|error| SnpmError::ScriptRun {
        name: script.to_string(),
        reason: error.to_string(),
    })?;

    if status.success() {
        Ok(())
    } else {
        let code = status.code().unwrap_or(1);
        Err(SnpmError::ScriptFailed {
            name: script.to_string(),
            code,
        })
    }
}
