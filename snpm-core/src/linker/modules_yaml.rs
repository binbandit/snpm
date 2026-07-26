use crate::{Result, SnpmConfig, SnpmError};

use serde::Serialize;
use std::fs;
use std::path::Path;

const FILE_NAME: &str = ".modules.yaml";

/// Announces where snpm keeps packages, for tools that resolve a dependency
/// and land outside the project.
///
/// `node_modules/<pkg>` points into the project's `.snpm`, which in turn
/// points into the shared store under the data dir. Tools that gate file
/// access on the project root — Vite's dev server most visibly — reject the
/// resolved path unless they are told about that directory.
///
/// Serialized as JSON, which is valid YAML, so pnpm-compatible readers parse
/// it and so does Vite, which reads this file with `JSON.parse`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Modules {
    virtual_store_dir: String,
    store_dir: String,
}

pub fn write_modules_yaml(config: &SnpmConfig, node_modules: &Path) -> Result<()> {
    if !node_modules.is_dir() {
        return Ok(());
    }

    let path = node_modules.join(FILE_NAME);
    let contents = contents(config);

    if fs::read_to_string(&path).is_ok_and(|current| current == contents) {
        return Ok(());
    }

    fs::write(&path, contents).map_err(|source| SnpmError::WriteFile { path, source })
}

fn contents(config: &SnpmConfig) -> String {
    let modules = Modules {
        virtual_store_dir: config.virtual_store_dir().display().to_string(),
        store_dir: config.packages_dir().display().to_string(),
    };

    serde_json::to_string_pretty(&modules).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::{FILE_NAME, contents, write_modules_yaml};
    use crate::SnpmConfig;

    use std::fs;
    use std::path::PathBuf;

    fn config(root: &std::path::Path) -> SnpmConfig {
        SnpmConfig {
            data_dir: root.join("data"),
            ..SnpmConfig::for_tests()
        }
    }

    #[test]
    fn announces_the_shared_store_as_an_absolute_path() {
        let dir = tempfile::tempdir().unwrap();
        let config = config(dir.path());

        let value: serde_json::Value = serde_json::from_str(&contents(&config)).unwrap();
        let virtual_store = value["virtualStoreDir"].as_str().unwrap();

        assert_eq!(
            PathBuf::from(virtual_store),
            config.virtual_store_dir(),
            "Vite only adds virtualStoreDir to its allow list when it is absolute"
        );
        assert!(PathBuf::from(virtual_store).is_absolute());
    }

    #[test]
    fn is_parseable_as_json_because_vite_does_not_use_a_yaml_reader() {
        let dir = tempfile::tempdir().unwrap();
        serde_json::from_str::<serde_json::Value>(&contents(&config(dir.path()))).unwrap();
    }

    #[test]
    fn reads_the_same_through_a_yaml_parser_so_pnpm_tooling_still_works() {
        let dir = tempfile::tempdir().unwrap();
        let written = contents(&config(dir.path()));

        let as_json: serde_json::Value = serde_json::from_str(&written).unwrap();
        let as_yaml: serde_json::Value = serde_yaml::from_str(&written).unwrap();

        assert_eq!(as_json, as_yaml);
    }

    #[test]
    fn writes_into_an_existing_node_modules() {
        let dir = tempfile::tempdir().unwrap();
        let node_modules = dir.path().join("node_modules");
        fs::create_dir_all(&node_modules).unwrap();

        write_modules_yaml(&config(dir.path()), &node_modules).unwrap();

        let written = fs::read_to_string(node_modules.join(FILE_NAME)).unwrap();
        assert_eq!(written, contents(&config(dir.path())));
    }

    #[test]
    fn skips_a_node_modules_that_does_not_exist() {
        let dir = tempfile::tempdir().unwrap();
        let node_modules = dir.path().join("node_modules");

        write_modules_yaml(&config(dir.path()), &node_modules).unwrap();

        assert!(!node_modules.join(FILE_NAME).exists());
    }

    #[test]
    fn leaves_an_unchanged_file_untouched() {
        let dir = tempfile::tempdir().unwrap();
        let node_modules = dir.path().join("node_modules");
        fs::create_dir_all(&node_modules).unwrap();
        let config = config(dir.path());

        write_modules_yaml(&config, &node_modules).unwrap();
        let first = fs::metadata(node_modules.join(FILE_NAME))
            .unwrap()
            .modified()
            .unwrap();

        write_modules_yaml(&config, &node_modules).unwrap();
        let second = fs::metadata(node_modules.join(FILE_NAME))
            .unwrap()
            .modified()
            .unwrap();

        assert_eq!(
            first, second,
            "a repeat install should not rewrite the file"
        );
    }
}
