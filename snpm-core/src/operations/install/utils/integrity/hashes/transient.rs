//! Content hash of dependencies whose source can change without the lockfile
//! moving.
//!
//! A registry dependency is immutable: a version resolves to one tarball with
//! one integrity, so the lockfile hash alone says whether the install is
//! current. A `file:` dependency is the opposite - it points at a working
//! directory that can be edited freely while its version stays put. Without
//! hashing that content, the hot path sees an unchanged lockfile and skips the
//! install, and the project keeps building against the previous copy.

use crate::resolve::{ResolutionGraph, ResolvedPackage};
use crate::{Result, SnpmError};

use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

use super::lockfile::NO_PATCH_HASH;

/// Directories never worth hashing: build output of the dependency itself, and
/// version-control metadata. Walking a local package's `node_modules` would
/// dominate the cost and says nothing about the package's own sources.
const SKIPPED_DIRS: [&str; 3] = ["node_modules", ".git", ".snpm"];

pub fn compute_transient_hash(graph: &ResolutionGraph) -> Result<String> {
    let mut sources: Vec<(&str, &ResolvedPackage)> = graph
        .packages
        .values()
        .filter_map(|package| local_source_path(&package.tarball).map(|path| (path, package)))
        .collect();

    if sources.is_empty() {
        return Ok(NO_PATCH_HASH.to_string());
    }

    sources.sort_by(|left, right| left.1.id.cmp(&right.1.id));

    let mut hasher = Sha256::new();
    for (path, package) in sources {
        hasher.update(package.id.name.as_bytes());
        hasher.update([0]);
        hasher.update(package.id.version.as_bytes());
        hasher.update([0]);
        hash_directory(Path::new(path), &mut hasher)?;
    }

    Ok(hex::encode(hasher.finalize()))
}

fn local_source_path(tarball: &str) -> Option<&str> {
    tarball.strip_prefix("file://")
}

/// Hash every file under `root`, in a deterministic order.
///
/// A missing directory hashes as a marker rather than failing: the dependency
/// is reported properly later, and the hash only has to change when the source
/// does.
fn hash_directory(root: &Path, hasher: &mut Sha256) -> Result<()> {
    if !root.is_dir() {
        hasher.update(b"__missing__");
        return Ok(());
    }

    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let mut entries: Vec<_> = fs::read_dir(&dir)
            .map_err(|source| SnpmError::ReadFile {
                path: dir.clone(),
                source,
            })?
            .filter_map(|entry| entry.ok())
            .collect();
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();

            let Ok(metadata) = entry.metadata() else {
                continue;
            };

            if metadata.is_dir() {
                if SKIPPED_DIRS.contains(&name.as_ref()) {
                    continue;
                }
                stack.push(path);
                continue;
            }

            let relative = path.strip_prefix(root).unwrap_or(&path);
            hasher.update(relative.to_string_lossy().as_bytes());
            hasher.update([0]);

            // Contents rather than mtime: an editor can rewrite a file within
            // the timestamp's resolution, and a stale build is exactly what
            // this hash exists to prevent.
            let bytes = fs::read(&path).map_err(|source| SnpmError::ReadFile {
                path: path.clone(),
                source,
            })?;
            hasher.update(&bytes);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolve::{PackageId, ResolutionRoot};
    use std::collections::BTreeMap;
    use tempfile::tempdir;

    fn graph_for(path: &Path) -> ResolutionGraph {
        let id = PackageId {
            name: "mylib".to_string(),
            version: "1.0.0".to_string(),
        };
        let package = ResolvedPackage {
            optional_dependencies: Default::default(),
            id: id.clone(),
            tarball: format!("file://{}", path.display()),
            integrity: None,
            dependencies: BTreeMap::new(),
            peer_dependencies: BTreeMap::new(),
            bundled_dependencies: None,
            has_bin: false,
            bin: None,
            platform: Default::default(),
        };
        ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::new(),
            },
            packages: BTreeMap::from([(id, package)]),
        }
    }

    #[test]
    fn a_graph_without_local_sources_hashes_to_the_empty_marker() {
        let graph = ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::new(),
            },
            packages: BTreeMap::new(),
        };
        assert_eq!(compute_transient_hash(&graph).unwrap(), NO_PATCH_HASH);
    }

    #[test]
    fn editing_a_local_source_changes_the_hash() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("index.js"), "original").unwrap();
        let graph = graph_for(dir.path());

        let before = compute_transient_hash(&graph).unwrap();
        fs::write(dir.path().join("index.js"), "changed").unwrap();
        let after = compute_transient_hash(&graph).unwrap();

        assert_ne!(before, after);
    }

    #[test]
    fn an_unchanged_local_source_hashes_the_same() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("index.js"), "original").unwrap();
        let graph = graph_for(dir.path());

        assert_eq!(
            compute_transient_hash(&graph).unwrap(),
            compute_transient_hash(&graph).unwrap()
        );
    }

    #[test]
    fn adding_a_file_changes_the_hash() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("index.js"), "original").unwrap();
        let graph = graph_for(dir.path());

        let before = compute_transient_hash(&graph).unwrap();
        fs::write(dir.path().join("extra.js"), "").unwrap();

        assert_ne!(before, compute_transient_hash(&graph).unwrap());
    }

    #[test]
    fn the_dependencys_own_node_modules_is_not_hashed() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("index.js"), "original").unwrap();
        let graph = graph_for(dir.path());
        let before = compute_transient_hash(&graph).unwrap();

        fs::create_dir_all(dir.path().join("node_modules/dep")).unwrap();
        fs::write(dir.path().join("node_modules/dep/index.js"), "noise").unwrap();

        assert_eq!(before, compute_transient_hash(&graph).unwrap());
    }
}
