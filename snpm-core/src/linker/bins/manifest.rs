use super::names::{resolve_bin_target, sanitize_bin_name, sanitize_explicit_bin_name};
use super::writer::create_bin_file;
use crate::project::BinField;
use crate::store::read_package_metadata_lossy;
use crate::{Result, SnpmError};

use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

pub fn link_bins(dest: &Path, bin_root: &Path, name: &str) -> Result<()> {
    let Some(bin) = read_bin_definition(dest)? else {
        return Ok(());
    };

    link_known_bins(dest, bin_root, name, &bin)
}

/// Link a package's bins directly into `bin_dir` — no `.bin` subdirectory.
/// Used for the global bin dir, where the launchers must sit exactly in
/// the directory users add to PATH.
pub fn link_bins_flat(dest: &Path, bin_dir: &Path, name: &str) -> Result<()> {
    let Some(bin) = read_bin_definition(dest)? else {
        return Ok(());
    };

    fs::create_dir_all(bin_dir).map_err(|source| SnpmError::WriteFile {
        path: bin_dir.to_path_buf(),
        source,
    })?;

    link_bin_entries(dest, bin_dir, name, &bin)
}

pub(in crate::linker::bins) fn link_bins_from_bundled_pkg(
    pkg_path: &Path,
    bin_dir: &Path,
    pkg_name: &str,
) -> Result<()> {
    let Some(bin) = read_bin_definition_lossy(pkg_path) else {
        return Ok(());
    };

    fs::create_dir_all(bin_dir).map_err(|source| SnpmError::WriteFile {
        path: bin_dir.to_path_buf(),
        source,
    })?;

    link_bin_entries(pkg_path, bin_dir, pkg_name, &bin)
}

pub(crate) fn link_known_bins(
    pkg_path: &Path,
    bin_root: &Path,
    pkg_name: &str,
    bin: &BinField,
) -> Result<()> {
    let bin_dir = bin_root.join(".bin");
    fs::create_dir_all(&bin_dir).map_err(|source| SnpmError::WriteFile {
        path: bin_dir.clone(),
        source,
    })?;

    link_bin_entries(pkg_path, &bin_dir, pkg_name, bin)
}

fn link_bin_entries(pkg_path: &Path, bin_dir: &Path, pkg_name: &str, bin: &BinField) -> Result<()> {
    for (bin_name, target) in collect_bin_entries(pkg_path, pkg_name, bin) {
        create_bin_file(bin_dir, &bin_name, &target)?;
    }

    Ok(())
}

/// The `(launcher name, target)` pairs a package's `bin` field resolves to,
/// without writing anything.
///
/// Separating enumeration from writing is what lets a caller with several
/// packages decide who wins a contested launcher name before touching disk.
pub(crate) fn collect_bin_entries(
    pkg_path: &Path,
    pkg_name: &str,
    bin: &BinField,
) -> Vec<(String, PathBuf)> {
    let mut entries = Vec::new();

    match bin {
        BinField::Single(script) => {
            if let Some(target) = resolve_bin_target(pkg_path, script)
                && let Some(bin_name) = sanitize_bin_name(pkg_name)
            {
                entries.push((bin_name, target));
            }
        }
        BinField::Map(map) => {
            for (entry_name, value) in map {
                if let Some(target) = resolve_bin_target(pkg_path, value)
                    && let Some(bin_name) = sanitize_explicit_bin_name(entry_name)
                {
                    entries.push((bin_name, target));
                }
            }
        }
    }

    entries
}

/// A package's `bin` definition, read from store metadata or its manifest.
pub(crate) fn read_bin_field(package_root: &Path) -> Result<Option<BinField>> {
    read_bin_definition(package_root)
}

#[derive(Deserialize)]
struct BinManifest {
    #[serde(default)]
    bin: Option<BinField>,
}

fn read_bin_definition(package_root: &Path) -> Result<Option<BinField>> {
    if let Some(metadata) = read_package_metadata_lossy(package_root) {
        return Ok(metadata.bin);
    }

    let manifest_path = package_root.join("package.json");
    if !manifest_path.is_file() {
        return Ok(None);
    }

    let data = fs::read_to_string(&manifest_path).map_err(|source| SnpmError::ReadFile {
        path: manifest_path.to_path_buf(),
        source,
    })?;
    let manifest =
        serde_json::from_str::<BinManifest>(&data).map_err(|source| SnpmError::ParseJson {
            path: manifest_path.to_path_buf(),
            source,
        })?;

    Ok(manifest.bin)
}

fn read_bin_definition_lossy(package_root: &Path) -> Option<BinField> {
    read_bin_definition(package_root).ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::{link_bins, link_known_bins};
    use crate::project::BinField;
    use crate::store::PACKAGE_METADATA_FILE;

    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn blocks_traversal_in_bin_name_and_script() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        let pkg_dir = root.join("node_modules").join("pkg");
        fs::create_dir_all(&pkg_dir).unwrap();

        fs::write(pkg_dir.join("safe.js"), "#!/usr/bin/env node\n").unwrap();

        let manifest = r#"{
            "name": "pkg",
            "version": "1.0.0",
            "bin": {
                "ok": "safe.js",
                "../escape": "safe.js",
                "escape-script": "../outside.js"
            }
        }"#;
        fs::write(pkg_dir.join("package.json"), manifest).unwrap();

        link_bins(&pkg_dir, &root.join("node_modules"), "pkg").unwrap();

        let bin_dir = root.join("node_modules").join(".bin");
        assert!(bin_dir.join("ok").exists());
        assert!(!bin_dir.join("escape").exists());
        assert!(!bin_dir.join("escape-script").exists());
        assert!(!root.join("node_modules").join("outside.js").exists());
    }

    #[test]
    fn links_known_bins_without_manifest() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        let pkg_dir = root.join("node_modules").join("pkg");
        fs::create_dir_all(&pkg_dir).unwrap();
        fs::write(pkg_dir.join("cli.js"), "#!/usr/bin/env node\n").unwrap();

        link_known_bins(
            &pkg_dir,
            &root.join("node_modules"),
            "pkg",
            &BinField::Single("cli.js".to_string()),
        )
        .unwrap();

        assert!(root.join("node_modules/.bin/pkg").exists());
    }

    #[test]
    fn link_bins_uses_store_metadata_without_manifest() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();
        let pkg_dir = root.join("node_modules").join("tool");
        fs::create_dir_all(&pkg_dir).unwrap();
        fs::write(pkg_dir.join("cli.js"), "#!/usr/bin/env node\n").unwrap();
        fs::write(
            pkg_dir.join(PACKAGE_METADATA_FILE),
            r#"{ "hasBin": true, "bin": "cli.js" }"#,
        )
        .unwrap();

        link_bins(&pkg_dir, &root.join("node_modules"), "tool").unwrap();

        assert!(root.join("node_modules/.bin/tool").exists());
    }
}
