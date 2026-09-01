use crate::resolve::{PackageId, ResolutionGraph, RootDependency};
use crate::{Result, SnpmError};

use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::bins::{collect_bin_entries, create_bin_file, read_bin_field};
use super::fs::{
    copy_dir, ensure_parent_dir, remove_symlink, symlink_dir_entry, symlink_is_correct,
};

pub(super) fn link_root_dependencies(
    root_deps: &[(&String, &RootDependency)],
    virtual_store_paths: &Arc<BTreeMap<PackageId, PathBuf>>,
    root_node_modules: &Path,
) -> Result<()> {
    root_deps
        .par_iter()
        .try_for_each(|(name, dep)| -> Result<()> {
            let id = &dep.resolved;
            let target = virtual_store_paths
                .get(id)
                .ok_or_else(|| SnpmError::GraphMissing {
                    name: id.name.clone(),
                    version: id.version.clone(),
                })?;

            let dest = root_node_modules.join(name);

            if symlink_is_correct(&dest, target) {
                return Ok(());
            }

            std::fs::remove_file(&dest).ok();
            std::fs::remove_dir_all(&dest).ok();

            if name.contains('/') {
                ensure_parent_dir(&dest)?;
            }

            symlink_dir_entry(target, &dest).or_else(|_| copy_dir(target, &dest))?;
            Ok(())
        })
}

/// Link every root dependency's launchers into `node_modules/.bin`.
///
/// Two packages can declare the same launcher name. Writing them from a
/// `par_iter` left the winner to thread scheduling, so the same lockfile could
/// resolve differently between runs. Candidates are gathered first, then a
/// winner is chosen, then the writes happen.
///
/// A package that owns the name - its own name is the launcher name - wins,
/// which is what someone depending on `tsc` expects over a package that merely
/// ships a `tsc` script. Ties fall to the lexically first package name, chosen
/// because it is stable rather than because it is meaningful.
pub(super) fn link_root_bins(
    root_deps: &[(&String, &RootDependency)],
    root_node_modules: &Path,
    graph: &ResolutionGraph,
) -> Result<()> {
    let bin_dir = root_node_modules.join(".bin");

    // Reading each package's manifest is the expensive half and is independent
    // per package, so it stays parallel; only the decision is serialized.
    let mut candidates: Vec<(&str, Vec<(String, PathBuf)>)> = root_deps
        .par_iter()
        .filter_map(|(name, dep)| {
            let package_root = root_node_modules.join(name);
            let bin = match graph
                .packages
                .get(&dep.resolved)
                .and_then(|pkg| pkg.bin.clone())
            {
                Some(bin) => Some(bin),
                // `has_bin = false` is not authoritative: the yarn lockfile
                // readers set it unconditionally because the format lacks the
                // field, so fall back to reading the manifest.
                None => match read_bin_field(&package_root) {
                    Ok(bin) => bin,
                    Err(error) => {
                        crate::console::warn(&format!("failed to read bins for {name}: {error}"));
                        None
                    }
                },
            }?;

            let entries = collect_bin_entries(&package_root, name, &bin);
            (!entries.is_empty()).then_some((name.as_str(), entries))
        })
        .collect();

    candidates.sort_by(|left, right| left.0.cmp(right.0));

    let mut claimed: BTreeSet<String> = BTreeSet::new();
    // Owners first, so they claim their name before anyone else can.
    for owns_name in [true, false] {
        for (package_name, entries) in &candidates {
            for (bin_name, target) in entries {
                if (bin_name.as_str() == *package_name) != owns_name {
                    continue;
                }
                if !claimed.insert(bin_name.clone()) {
                    continue;
                }
                if let Err(error) = create_bin_file(&bin_dir, bin_name, target) {
                    crate::console::warn(&format!(
                        "failed to link bin {bin_name} for {package_name}: {error}"
                    ));
                }
            }
        }
    }

    Ok(())
}

/// Remove root `node_modules` entries that snpm created for packages no
/// longer part of the install set. Without this, `snpm remove` (and a
/// prod-only install after adding dev deps) leaves stale links behind
/// forever — node_modules only ever grows.
///
/// Only symlinks pointing into one of snpm's virtual-store roots are
/// candidates. `snpm link` targets live under `<data>/global`, outside
/// every virtual-store root, so they are never candidates. `file:`/`link:`
/// deps and workspace cross-links can materialize into `<root>/.snpm`
/// (which *is* a prune root), so they are kept safe by the `keep` set —
/// not by their link target. Real directories from the copy_dir fallback
/// (filesystems without symlink support) carry no provenance and are
/// left alone — pruning there would risk deleting user-created
/// directories.
pub(super) fn prune_stale_root_entries(
    root_node_modules: &Path,
    keep: &std::collections::BTreeSet<String>,
    virtual_store_roots: &[PathBuf],
) {
    let Ok(entries) = std::fs::read_dir(root_node_modules) else {
        return;
    };

    for entry in entries.flatten() {
        let file_name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();

        if file_name.starts_with('@') && path.is_dir() && !path.is_symlink() {
            if let Ok(scoped) = std::fs::read_dir(&path) {
                for scoped_entry in scoped.flatten() {
                    let scoped_name = format!(
                        "{}/{}",
                        file_name,
                        scoped_entry.file_name().to_string_lossy()
                    );
                    prune_entry_if_stale(
                        &scoped_entry.path(),
                        &scoped_name,
                        keep,
                        virtual_store_roots,
                    );
                }
            }
            // Drop the scope dir once it's empty.
            let _ = std::fs::remove_dir(&path);
            continue;
        }

        prune_entry_if_stale(&path, &file_name, keep, virtual_store_roots);
    }

    prune_dangling_bin_launchers(&root_node_modules.join(".bin"));
}

fn prune_entry_if_stale(
    path: &Path,
    name: &str,
    keep: &std::collections::BTreeSet<String>,
    virtual_store_roots: &[PathBuf],
) {
    if keep.contains(name) || !path.is_symlink() {
        return;
    }

    let Ok(target) = std::fs::read_link(path) else {
        return;
    };

    if virtual_store_roots
        .iter()
        .any(|root| target.starts_with(root))
    {
        remove_symlink(path);
    }
}

/// Launchers whose target vanished (because the package's root link was
/// just pruned) are dead weight; drop them.
fn prune_dangling_bin_launchers(bin_dir: &Path) {
    let Ok(entries) = std::fs::read_dir(bin_dir) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_symlink() && std::fs::metadata(&path).is_err() {
            remove_symlink(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::link_root_bins;
    use crate::project::BinField;
    use crate::resolve::{
        PackageId, ResolutionGraph, ResolutionRoot, ResolvedPackage, RootDependency,
    };

    use std::collections::BTreeMap;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn link_root_bins_uses_graph_bin_metadata_without_manifest() {
        let dir = tempdir().unwrap();
        let root_node_modules = dir.path().join("node_modules");
        let package_dir = root_node_modules.join("tool");
        fs::create_dir_all(&package_dir).unwrap();
        fs::write(package_dir.join("cli.js"), "#!/usr/bin/env node\n").unwrap();

        let package_id = PackageId {
            name: "tool".to_string(),
            version: "1.0.0".to_string(),
        };
        let root_dep = RootDependency {
            requested: "^1.0.0".to_string(),
            resolved: package_id.clone(),
        };
        let graph = ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::from([("tool".to_string(), root_dep.clone())]),
            },
            packages: BTreeMap::from([(
                package_id.clone(),
                ResolvedPackage {
                    optional_dependencies: Default::default(),
                    platform: Default::default(),
                    id: package_id,
                    tarball: String::new(),
                    integrity: None,
                    dependencies: BTreeMap::new(),
                    peer_dependencies: BTreeMap::new(),
                    bundled_dependencies: None,
                    has_bin: true,
                    bin: Some(BinField::Single("cli.js".to_string())),
                },
            )]),
        };

        let dep_name = "tool".to_string();
        let deps = vec![(&dep_name, &root_dep)];
        link_root_bins(&deps, &root_node_modules, &graph).unwrap();

        assert!(root_node_modules.join(".bin/tool").exists());
    }

    #[test]
    fn link_root_bins_falls_back_to_manifest_when_has_bin_is_false() {
        // Yarn lockfile imports leave `has_bin=false` and `bin=None` even
        // for packages with bin entries. link_root_bins must still discover
        // the bin from the extracted package.json — otherwise webpack/jest/
        // redux installs end up with empty .bin/ and root prepare scripts
        // fail with "husky: command not found".
        let dir = tempdir().unwrap();
        let root_node_modules = dir.path().join("node_modules");
        let package_dir = root_node_modules.join("husky");
        fs::create_dir_all(&package_dir).unwrap();
        fs::write(package_dir.join("bin.js"), "#!/usr/bin/env node\n").unwrap();
        fs::write(
            package_dir.join("package.json"),
            r#"{"name":"husky","version":"9.0.0","bin":"bin.js"}"#,
        )
        .unwrap();

        let package_id = PackageId {
            name: "husky".to_string(),
            version: "9.0.0".to_string(),
        };
        let root_dep = RootDependency {
            requested: "^9.0.0".to_string(),
            resolved: package_id.clone(),
        };
        let graph = ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::from([("husky".to_string(), root_dep.clone())]),
            },
            packages: BTreeMap::from([(
                package_id.clone(),
                ResolvedPackage {
                    optional_dependencies: Default::default(),
                    platform: Default::default(),
                    id: package_id,
                    tarball: String::new(),
                    integrity: None,
                    dependencies: BTreeMap::new(),
                    peer_dependencies: BTreeMap::new(),
                    bundled_dependencies: None,
                    // Simulate a yarn lockfile import: bin info is missing.
                    has_bin: false,
                    bin: None,
                },
            )]),
        };

        let dep_name = "husky".to_string();
        let deps = vec![(&dep_name, &root_dep)];
        link_root_bins(&deps, &root_node_modules, &graph).unwrap();

        assert!(
            root_node_modules.join(".bin/husky").exists(),
            "must fall through to manifest read when has_bin=false"
        );
    }
}

#[cfg(test)]
mod bin_conflict_tests {
    use super::link_root_bins;
    use crate::project::BinField;
    use crate::resolve::{
        PackageId, ResolutionGraph, ResolutionRoot, ResolvedPackage, RootDependency,
    };

    use std::collections::BTreeMap;
    use std::fs;
    use tempfile::tempdir;

    fn package(name: &str, launcher: &str) -> (PackageId, ResolvedPackage) {
        let id = PackageId {
            name: name.to_string(),
            version: "1.0.0".to_string(),
        };
        let package = ResolvedPackage {
            optional_dependencies: Default::default(),
            id: id.clone(),
            tarball: String::new(),
            integrity: None,
            dependencies: BTreeMap::new(),
            peer_dependencies: BTreeMap::new(),
            bundled_dependencies: None,
            has_bin: true,
            bin: Some(BinField::Map(BTreeMap::from([(
                launcher.to_string(),
                "cli.js".to_string(),
            )]))),
            platform: Default::default(),
        };
        (id, package)
    }

    /// Both packages declare a launcher named `tool`; only one can own the file.
    fn winner_for(names: &[&str]) -> String {
        let dir = tempdir().unwrap();
        let node_modules = dir.path().join("node_modules");

        let mut packages = BTreeMap::new();
        let mut root_dependencies = BTreeMap::new();
        for name in names {
            let package_root = node_modules.join(name);
            fs::create_dir_all(&package_root).unwrap();
            fs::write(package_root.join("cli.js"), format!("from-{name}")).unwrap();

            let (id, package) = package(name, "tool");
            packages.insert(id.clone(), package);
            root_dependencies.insert(
                name.to_string(),
                RootDependency {
                    requested: "^1".to_string(),
                    resolved: id,
                },
            );
        }

        let graph = ResolutionGraph {
            root: ResolutionRoot {
                dependencies: root_dependencies.clone(),
            },
            packages,
        };
        let root_deps: Vec<(&String, &RootDependency)> = root_dependencies.iter().collect();

        link_root_bins(&root_deps, &node_modules, &graph).unwrap();

        let launcher = node_modules.join(".bin/tool");
        let target = fs::read_link(&launcher).unwrap_or(launcher);
        fs::read_to_string(target).unwrap()
    }

    #[test]
    fn the_package_owning_the_launcher_name_wins() {
        // `aaa` sorts first, so a purely lexical rule would pick it.
        assert_eq!(winner_for(&["aaa", "tool"]), "from-tool");
    }

    #[test]
    fn a_contested_name_resolves_the_same_way_every_time() {
        // The old `par_iter` left this to thread scheduling.
        let first = winner_for(&["alpha", "beta", "gamma"]);
        for _ in 0..8 {
            assert_eq!(winner_for(&["alpha", "beta", "gamma"]), first);
        }
        assert_eq!(first, "from-alpha", "ties should fall to the first name");
    }
}
