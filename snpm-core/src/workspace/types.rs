use crate::{Project, Result, SnpmError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Deserialize)]
pub struct WorkspaceConfig {
    /// Optional: a `pnpm-workspace.yaml` carrying only settings is normal from
    /// pnpm 10 on - `pnpm approve-builds` writes exactly that - and means the
    /// root is a single project, not a workspace with no members.
    #[serde(default)]
    pub packages: Vec<String>,
    /// pnpm 10 moved `overrides` out of the root manifest and into this file.
    /// Reading only the manifest form meant a security pin recorded here was
    /// parsed and then silently discarded.
    #[serde(default)]
    pub overrides: BTreeMap<String, String>,
    /// Same move as `overrides`: pnpm 10 records patched dependencies here.
    #[serde(default, rename = "patchedDependencies")]
    pub patched_dependencies: BTreeMap<String, String>,
    /// The `tasks` section: a script name mapped to how it should be
    /// scheduled across the workspace.
    #[serde(default)]
    pub tasks: BTreeMap<String, TaskSettings>,
    #[serde(default)]
    pub catalog: BTreeMap<String, String>,
    #[serde(default)]
    pub catalogs: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default, rename = "onlyBuiltDependencies")]
    pub only_built_dependencies: Vec<String>,
    #[serde(default, rename = "ignoredBuiltDependencies")]
    pub ignored_built_dependencies: Vec<String>,
    #[serde(
        default,
        rename = "disableGlobalVirtualStoreForPackages",
        alias = "disable-global-virtual-store-for-packages"
    )]
    pub disable_global_virtual_store_for_packages: Option<Vec<String>>,
    #[serde(default)]
    pub hoisting: Option<String>,
}

/// One entry in the `tasks` section. The key is a script name, so `snpm run -r
/// <name>` runs that script in every selected project, ordered by these rules.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskSettings {
    /// How many copies of this task may run at once. `None` leaves it to the
    /// scheduler's default.
    #[serde(default)]
    pub concurrency: Option<usize>,
    /// What must finish before this task may start. `^name` names the task in
    /// each of the project's workspace dependencies; a bare `name` names the
    /// task in the same project.
    ///
    /// `None` and `Some(vec![])` are deliberately different. A task the section
    /// never mentions defaults to depending on itself upstream (`^<own name>`),
    /// which is what makes `build` wait for its dependencies without anyone
    /// writing it down. An entry that exists but omits `dependsOn` declares an
    /// empty list: it depends on nothing and may start immediately.
    #[serde(default)]
    pub depends_on: Option<Vec<String>>,
}

impl TaskSettings {
    /// The dependency list for a task named `task`, applying the default that
    /// only holds for a task with no entry at all.
    pub fn effective_depends_on(settings: Option<&Self>, task: &str) -> Vec<String> {
        match settings {
            Some(settings) => settings.depends_on.clone().unwrap_or_default(),
            None => vec![format!("^{task}")],
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CatalogConfig {
    #[serde(default)]
    pub catalog: BTreeMap<String, String>,
    #[serde(default)]
    pub catalogs: BTreeMap<String, BTreeMap<String, String>>,
}

impl CatalogConfig {
    pub fn load(root: &Path) -> Result<Option<Self>> {
        let path = root.join("snpm-catalog.yaml");
        if !path.is_file() {
            return Ok(None);
        }

        let data = fs::read_to_string(&path).map_err(|source| SnpmError::ReadFile {
            path: path.clone(),
            source,
        })?;

        let config: Self =
            serde_yaml::from_str(&data).map_err(|err| SnpmError::WorkspaceConfig {
                path: path.clone(),
                reason: err.to_string(),
            })?;

        Ok(Some(config))
    }
}

#[derive(Debug, Deserialize)]
pub struct OverridesConfig {
    #[serde(default)]
    pub overrides: BTreeMap<String, String>,
}

impl OverridesConfig {
    pub fn load(root: &Path) -> Result<Option<Self>> {
        let path = root.join("snpm-overrides.yaml");
        if !path.is_file() {
            return Ok(None);
        }

        let data = fs::read_to_string(&path).map_err(|source| SnpmError::ReadFile {
            path: path.clone(),
            source,
        })?;

        let config: Self =
            serde_yaml::from_str(&data).map_err(|err| SnpmError::WorkspaceConfig {
                path: path.clone(),
                reason: err.to_string(),
            })?;

        Ok(Some(config))
    }
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub projects: Vec<Project>,
    pub config: WorkspaceConfig,
}

impl Workspace {
    pub fn discover(start: &Path) -> Result<Option<Self>> {
        crate::workspace::discovery::discover_workspace(start)
    }

    pub fn project_by_name(&self, name: &str) -> Option<&Project> {
        self.projects
            .iter()
            .find(|project| project.manifest.name.as_deref() == Some(name))
    }
}
