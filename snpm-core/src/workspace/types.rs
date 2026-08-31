use crate::{Project, Result, SnpmError};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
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
