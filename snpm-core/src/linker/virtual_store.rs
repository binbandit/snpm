use crate::patch::{get_patched_dependencies, parse_patch_key};
use crate::resolve::{PackageId, ResolutionGraph, ResolvedPackage};
use crate::store::PACKAGE_METADATA_FILE;
use crate::{Project, Result, SnpmConfig, SnpmError, Workspace, lifecycle};

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

use super::bins::{link_bins, link_known_bins};
use super::fs::{
    copy_dir, ensure_parent_dir, link_dir, package_node_modules, symlink_dir_entry,
    symlink_is_correct,
};

const VIRTUAL_DEPENDENCY_STATE_FILE: &str = ".snpm-dependencies.bin";
const VIRTUAL_DEPENDENCY_STATE_VERSION: u32 = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct VirtualDependencyState {
    version: u32,
    dependency_hash: String,
    directory_seconds: u64,
    directory_nanoseconds: u32,
}

pub(crate) fn populate_shared_virtual_store_for_packages(
    config: &SnpmConfig,
    graph: &ResolutionGraph,
    store_paths: &BTreeMap<PackageId, PathBuf>,
    shared_package_ids: &BTreeSet<PackageId>,
) -> Result<Arc<BTreeMap<PackageId, PathBuf>>> {
    let shared_virtual_store_dir = config.virtual_store_dir();
    fs::create_dir_all(&shared_virtual_store_dir).map_err(|source| SnpmError::WriteFile {
        path: shared_virtual_store_dir.clone(),
        source,
    })?;

    let entry_hashes = global_virtual_store_entry_hashes(graph);
    let resolved_peers = resolve_unique_peers(graph);

    // Pre-compute every shared package's final path. Locations are
    // deterministic from (id, entry_hash); doing this once up front lets
    // each per-package task look up its own + every dep's location without
    // waiting for other tasks.
    let shared_paths: BTreeMap<PackageId, PathBuf> = shared_package_ids
        .iter()
        .map(|id| {
            (
                id.clone(),
                hashed_virtual_package_location(&shared_virtual_store_dir, id, Some(&entry_hashes)),
            )
        })
        .collect();

    let shared_paths = Arc::new(shared_paths);

    // One par_iter per shared package: materialize the package directory
    // (reflink/link from store) AND wire up its dep symlinks inside the
    // same node_modules. Previously this was two passes (materialize, then
    // link_selected_virtual_dependencies); folding them halves the per-
    // package task-spawn overhead and keeps the package's data hot in
    // cache across the two related fs operations.
    let packages: Vec<&PackageId> = shared_package_ids.iter().collect();
    let materialize_results: Vec<Result<()>> = packages
        .par_iter()
        .map(|id| -> Result<()> {
            let package_location = &shared_paths[*id];
            materialize_one_package(config, store_paths, id, package_location)?;

            let package = graph
                .packages
                .get(*id)
                .ok_or_else(|| SnpmError::GraphMissing {
                    name: id.name.clone(),
                    version: id.version.clone(),
                })?;
            let peers = resolved_peers.get(*id);
            wire_dep_symlinks_into(package_location, id, package, peers, &shared_paths)
        })
        .collect();

    for result in materialize_results {
        result?;
    }

    let shared_ids: Vec<PackageId> = shared_package_ids.iter().cloned().collect();
    link_dep_bins_for_packages(&shared_paths, graph, &shared_ids);

    Ok(shared_paths)
}

/// Reflink/link a single package from the store into `package_location` if
/// the slot is missing or stale. Idempotent: returns early on a warm hit
/// detected via the presence of the snpm metadata file.
fn materialize_one_package(
    config: &SnpmConfig,
    store_paths: &BTreeMap<PackageId, PathBuf>,
    id: &PackageId,
    package_location: &Path,
) -> Result<()> {
    if virtual_package_ready(package_location) {
        return Ok(());
    }

    let store_path = store_paths.get(id).ok_or_else(|| SnpmError::StoreMissing {
        name: id.name.clone(),
        version: id.version.clone(),
    })?;

    if let Ok(metadata) = package_location.symlink_metadata() {
        if metadata.file_type().is_dir() && !metadata.file_type().is_symlink() {
            fs::remove_dir_all(package_location).ok();
        } else {
            fs::remove_file(package_location).ok();
        }
    }

    // Link into a staging sibling and rename into place. `link_dir`
    // writes files in parallel with no ordering guarantee, so linking
    // directly into `package_location` could leave a partial tree that
    // `virtual_package_ready` (metadata file present, or legacy
    // non-empty-dir check) later mistakes for a warm hit. A rename is
    // atomic: the final location is either absent or complete.
    let staging = staging_location_for(package_location);
    if staging.exists() {
        fs::remove_dir_all(&staging).ok();
    }

    if let Err(error) = link_dir(config, store_path, &staging) {
        fs::remove_dir_all(&staging).ok();
        return Err(error);
    }

    match fs::rename(&staging, package_location) {
        Ok(()) => Ok(()),
        Err(source) => {
            // A concurrent install may have won the rename; that's a
            // success as far as this materialization is concerned.
            fs::remove_dir_all(&staging).ok();
            if virtual_package_ready(package_location) {
                Ok(())
            } else {
                Err(SnpmError::WriteFile {
                    path: package_location.to_path_buf(),
                    source,
                })
            }
        }
    }
}

fn staging_location_for(package_location: &Path) -> PathBuf {
    let file_name = package_location
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "package".to_string());
    package_location.with_file_name(format!(".{file_name}.linking.{}", std::process::id()))
}

/// Create one symlink per dep inside `package_location`'s sibling
/// `node_modules`, pointing at each dep's location resolved from
/// `dep_locations`. Reuses the dependency-state file as a warm-hit gate so
/// subsequent installs do nothing when nothing changed.
fn wire_dep_symlinks_into(
    package_location: &Path,
    id: &PackageId,
    package: &crate::resolve::ResolvedPackage,
    peers: Option<&BTreeMap<String, PackageId>>,
    dep_locations: &BTreeMap<PackageId, PathBuf>,
) -> Result<()> {
    // Resolved peers are wired alongside the package's own dependencies so
    // that a shared entry is self-contained: Node finds the peer inside
    // the entry's node_modules without walking up out of the store.
    // `resolve_unique_peers` guarantees peer names are disjoint from
    // dependency names, so this merge never overwrites a dependency edge.
    let wired: BTreeMap<&String, &PackageId> = package
        .dependencies
        .iter()
        .chain(peers.into_iter().flatten())
        .collect();

    if wired.is_empty() {
        remove_dependency_state(package_location, &id.name);
        return Ok(());
    }

    let dependency_hash = dependency_state_hash(&wired, dep_locations)?;
    if dependency_state_matches(package_location, &id.name, &dependency_hash) {
        return Ok(());
    }

    let package_node_modules =
        package_node_modules(package_location, &id.name).ok_or_else(|| {
            SnpmError::GraphMissing {
                name: id.name.clone(),
                version: id.version.clone(),
            }
        })?;

    for (dep_name, dep_id) in &wired {
        let dep_target = dep_locations
            .get(*dep_id)
            .ok_or_else(|| SnpmError::GraphMissing {
                name: dep_id.name.clone(),
                version: dep_id.version.clone(),
            })?;
        let dep_link = package_node_modules.join(dep_name);

        let dep_metadata = dep_link.symlink_metadata().ok();
        if let Some(metadata) = dep_metadata.as_ref()
            && metadata.file_type().is_symlink()
            && symlink_is_correct(&dep_link, dep_target)
        {
            continue;
        }

        if let Some(metadata) = dep_metadata {
            if metadata.file_type().is_dir() && !metadata.file_type().is_symlink() {
                fs::remove_dir_all(&dep_link).ok();
            } else {
                fs::remove_file(&dep_link).ok();
            }
        }

        ensure_parent_dir(&dep_link)?;
        symlink_dir_entry(dep_target, &dep_link).or_else(|_| copy_dir(dep_target, &dep_link))?;
    }

    write_dependency_state(package_location, &id.name, &dependency_hash)
}

/// Populate `<virtual_id_dir>/node_modules/.bin/` for each package by walking
/// every dep's bin field. Runs as a separate pass so all sibling targets are
/// already materialized by the time we resolve their bin paths — important
/// because `create_bin_file` skips entries whose target file doesn't exist.
///
/// Without this, postinstall scripts that shell out to a sibling CLI (e.g.
/// `unrs-resolver`'s postinstall calling `napi-postinstall`) fail with
/// "command not found" — there is no entry in this env's `.bin/`.
fn link_dep_bins_for_packages(
    dep_locations: &BTreeMap<PackageId, PathBuf>,
    graph: &ResolutionGraph,
    package_ids: &[PackageId],
) {
    package_ids.par_iter().for_each(|id| {
        let Some(package_location) = dep_locations.get(id) else {
            return;
        };
        let Some(package) = graph.packages.get(id) else {
            return;
        };
        if package.dependencies.is_empty() {
            return;
        }
        let Some(package_node_modules) = package_node_modules(package_location, &id.name) else {
            return;
        };
        for (dep_name, dep_id) in &package.dependencies {
            let Some(dep_target) = dep_locations.get(dep_id) else {
                continue;
            };
            // `has_bin=false` is not authoritative for yarn lockfile imports
            // (the format doesn't carry the field), so don't skip on it.
            // Fall through to `link_bins`, which reads the actual
            // package.json and is a no-op when there's no bin.
            let result = match graph.packages.get(dep_id).and_then(|pkg| pkg.bin.as_ref()) {
                Some(bin) => link_known_bins(dep_target, &package_node_modules, dep_name, bin),
                None => link_bins(dep_target, &package_node_modules, dep_name),
            };
            if let Err(error) = result {
                crate::console::warn(&format!(
                    "failed to link bins for dep {} of {}: {}",
                    dep_name, id.name, error
                ));
            }
        }
    });
}

pub(super) fn populate_virtual_store(
    virtual_store_dir: &Path,
    graph: &ResolutionGraph,
    store_paths: &BTreeMap<PackageId, PathBuf>,
    config: &SnpmConfig,
    workspace: Option<&Workspace>,
    project: &Project,
) -> Result<Arc<BTreeMap<PackageId, PathBuf>>> {
    let locally_materialized_ids =
        local_global_virtual_store_package_ids(config, workspace, &[project], graph);
    log_locally_materialized_packages(&locally_materialized_ids);

    let shared_package_ids = shared_package_ids(graph, &locally_materialized_ids);
    let shared_paths = populate_shared_virtual_store_for_packages(
        config,
        graph,
        store_paths,
        &shared_package_ids,
    )?;

    // Pre-compute every project-view path so each task in the par_iter can
    // resolve its own *and* every dep's location without waiting on other
    // tasks. Same trick as the shared-store par_iter above.
    let project_paths: Arc<BTreeMap<PackageId, PathBuf>> = Arc::new(
        graph
            .packages
            .keys()
            .map(|id| (id.clone(), virtual_package_location(virtual_store_dir, id)))
            .collect(),
    );

    let packages: Vec<&PackageId> = graph.packages.keys().collect();
    let results: Vec<Result<()>> = packages
        .par_iter()
        .map(|id| -> Result<()> {
            let package_location = &project_paths[*id];
            let should_materialize_locally = locally_materialized_ids.contains(*id);

            let location_metadata = package_location.symlink_metadata().ok();

            let already_ready = if should_materialize_locally {
                // A `file:` source is a live directory: a completed entry says
                // an earlier copy finished, not that it still matches. Only
                // reached once the transient hash changed, so an untouched
                // local package short-circuits before this.
                !is_local_source(graph, id) && virtual_package_ready(package_location)
            } else {
                let shared_target =
                    shared_paths
                        .get(*id)
                        .ok_or_else(|| SnpmError::StoreMissing {
                            name: id.name.clone(),
                            version: id.version.clone(),
                        })?;
                location_metadata
                    .as_ref()
                    .map(|metadata| metadata.file_type().is_symlink())
                    .unwrap_or(false)
                    && symlink_is_correct(package_location, shared_target)
            };

            if !already_ready {
                if let Some(metadata) = location_metadata {
                    if metadata.file_type().is_dir() && !metadata.file_type().is_symlink() {
                        fs::remove_dir_all(package_location).ok();
                    } else {
                        fs::remove_file(package_location).ok();
                    }
                }

                if should_materialize_locally {
                    let store_path =
                        store_paths
                            .get(*id)
                            .ok_or_else(|| SnpmError::StoreMissing {
                                name: id.name.clone(),
                                version: id.version.clone(),
                            })?;
                    link_dir(config, store_path, package_location)?;
                } else {
                    let shared_target =
                        shared_paths
                            .get(*id)
                            .ok_or_else(|| SnpmError::StoreMissing {
                                name: id.name.clone(),
                                version: id.version.clone(),
                            })?;
                    ensure_parent_dir(package_location)?;
                    if symlink_dir_entry(shared_target, package_location).is_err() {
                        let store_path =
                            store_paths
                                .get(*id)
                                .ok_or_else(|| SnpmError::StoreMissing {
                                    name: id.name.clone(),
                                    version: id.version.clone(),
                                })?;
                        link_dir(config, store_path, package_location)?;
                    }
                }
            }

            // Wire dep symlinks for project-locally-materialized packages.
            // Shared packages don't need this step: their deps were already
            // linked inside the shared store entry by
            // `populate_shared_virtual_store_for_packages`, and Node finds
            // them by following the project-view symlink into the shared
            // store.
            if should_materialize_locally {
                let package = graph
                    .packages
                    .get(*id)
                    .ok_or_else(|| SnpmError::GraphMissing {
                        name: id.name.clone(),
                        version: id.version.clone(),
                    })?;
                // Project-local packages keep peers unwired: an ambiguous
                // or unresolved peer is reached through the project root
                // node_modules by Node's normal upward walk.
                wire_dep_symlinks_into(package_location, id, package, None, &project_paths)?;
            }

            Ok(())
        })
        .collect();

    for result in results {
        result?;
    }

    // Second pass: link `.bin/` entries for sibling deps in every locally-
    // materialized package's isolated node_modules. Done after all materialize
    // + wire passes so dep target files exist when `create_bin_file` checks
    // for them.
    let local_ids: Vec<PackageId> = locally_materialized_ids.iter().cloned().collect();
    link_dep_bins_for_packages(&project_paths, graph, &local_ids);

    Ok(project_paths)
}

/// Resolve every package's REQUIRED peer dependencies to a concrete
/// graph package, deterministically. A package appears in the result
/// only when *all* of its required peers have at least one satisfying
/// version in the graph; a package with a genuinely missing peer is
/// omitted and stays project-local (we can't wire a peer that doesn't
/// exist).
///
/// When more than one installed version satisfies a peer range, we pick
/// the dominant provider — the version the project root depends on if it
/// satisfies, else the highest satisfying version. That is the same
/// version Node's upward walk would bind under the hoisted layout, so
/// the outcome is identical to the old project-local fallback but the
/// package can now be shared: the chosen peer is wired into the entry's
/// own node_modules and folded into the entry hash, so `react-dom +
/// react@18` and `react-dom + react@17` still get distinct shared
/// entries. (Fully distinct per-consumer bindings would require node
/// duplication; that is a separate change.)
pub(crate) fn resolve_unique_peers(
    graph: &ResolutionGraph,
) -> BTreeMap<PackageId, BTreeMap<String, PackageId>> {
    let mut ids_by_name: BTreeMap<&str, Vec<&PackageId>> = BTreeMap::new();
    for id in graph.packages.keys() {
        ids_by_name.entry(id.name.as_str()).or_default().push(id);
    }

    let mut resolved = BTreeMap::new();
    for (id, package) in &graph.packages {
        if package.peer_dependencies.is_empty() {
            continue;
        }

        let mut peer_map = BTreeMap::new();
        let mut all_satisfied = true;
        for (peer_name, peer_range) in &package.peer_dependencies {
            // A peer that is also a direct dependency is already provided
            // by that dependency edge. Resolving it as an external peer
            // could pick a different version and, once wired, clobber the
            // concretely-resolved dependency — so treat it as satisfied
            // and leave it out of the peer map (the dep does the wiring).
            if package.dependencies.contains_key(peer_name) {
                continue;
            }

            let Ok(range) = crate::version::parse_range_set(peer_name, peer_range) else {
                all_satisfied = false;
                break;
            };
            match select_dominant_peer(peer_name, &range, &ids_by_name, graph) {
                Some(peer_id) => {
                    peer_map.insert(peer_name.clone(), peer_id);
                }
                None => {
                    all_satisfied = false;
                    break;
                }
            }
        }

        // Insert even when `peer_map` is empty (every required peer was a
        // dependency): the package is self-contained for its peers and so
        // stays shareable — the presence of the key is what marks it as
        // "peers resolved" for the project-local decision.
        if all_satisfied {
            resolved.insert(id.clone(), peer_map);
        }
    }

    resolved
}

/// Pick the concrete peer version for `peer_name` under `range`: the
/// root-declared version if it satisfies, otherwise the highest
/// satisfying installed version. `None` when nothing satisfies.
fn select_dominant_peer(
    peer_name: &str,
    range: &snpm_semver::RangeSet,
    ids_by_name: &BTreeMap<&str, Vec<&PackageId>>,
    graph: &ResolutionGraph,
) -> Option<PackageId> {
    let satisfies = |id: &PackageId| {
        snpm_semver::parse_version(&id.version)
            .map(|version| range.matches(&version))
            .unwrap_or(false)
    };

    // The root's choice dominates — it is what gets hoisted to the
    // project root and therefore what Node's upward walk would bind.
    if let Some(root_dep) = graph.root.dependencies.get(peer_name)
        && root_dep.resolved.name == peer_name
        && satisfies(&root_dep.resolved)
    {
        return Some(root_dep.resolved.clone());
    }

    ids_by_name
        .get(peer_name)
        .into_iter()
        .flatten()
        .filter(|candidate| satisfies(candidate))
        .max_by(|left, right| {
            match (
                snpm_semver::parse_version(&left.version),
                snpm_semver::parse_version(&right.version),
            ) {
                (Ok(left_version), Ok(right_version)) => left_version.cmp(&right_version),
                _ => left.version.cmp(&right.version),
            }
        })
        .map(|id| (*id).clone())
}

pub(crate) fn local_global_virtual_store_package_ids(
    config: &SnpmConfig,
    workspace: Option<&Workspace>,
    projects: &[&Project],
    graph: &ResolutionGraph,
) -> BTreeSet<PackageId> {
    let patched_package_ids = patched_package_ids(projects);
    let resolved_peers = resolve_unique_peers(graph);
    let mut local = BTreeSet::new();

    for (id, package) in &graph.packages {
        if package_is_project_local(
            config,
            workspace,
            &patched_package_ids,
            &resolved_peers,
            id,
            package,
        ) {
            local.insert(id.clone());
        }
    }

    let mut changed = true;
    while changed {
        changed = false;
        for (id, package) in &graph.packages {
            if local.contains(id) {
                continue;
            }
            let dep_local = package
                .dependencies
                .values()
                .any(|dep_id| local.contains(dep_id));
            // A package whose resolved peer is itself project-local must
            // also be local: the shared entry would otherwise point its
            // wired peer symlink at a project-specific path.
            let peer_local = resolved_peers
                .get(id)
                .map(|peers| peers.values().any(|peer_id| local.contains(peer_id)))
                .unwrap_or(false);
            if dep_local || peer_local {
                local.insert(id.clone());
                changed = true;
            }
        }
    }

    local
}

pub(crate) fn log_locally_materialized_packages(package_ids: &BTreeSet<PackageId>) {
    if package_ids.is_empty() {
        return;
    }

    let names = package_ids
        .iter()
        .map(|id| id.name.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ");
    crate::console::verbose(&format!(
        "materializing {names} project-locally because they are not global-store safe"
    ));
}

fn package_disables_global_virtual_store(
    config: &SnpmConfig,
    workspace: Option<&Workspace>,
    package_name: &str,
) -> bool {
    if let Some(workspace) = workspace
        && let Some(packages) = &workspace.config.disable_global_virtual_store_for_packages
    {
        return packages
            .iter()
            .any(|candidate| candidate.as_str() == package_name);
    }

    config
        .disable_global_virtual_store_for_packages
        .contains(package_name)
}

fn package_is_project_local(
    config: &SnpmConfig,
    workspace: Option<&Workspace>,
    patched_package_ids: &BTreeSet<PackageId>,
    resolved_peers: &BTreeMap<PackageId, BTreeMap<String, PackageId>>,
    id: &PackageId,
    package: &ResolvedPackage,
) -> bool {
    package_disables_global_virtual_store(config, workspace, &id.name)
        || patched_package_ids.contains(id)
        || lifecycle::is_dep_script_allowed(config, workspace, &id.name)
        || package_has_project_local_source(package)
        // Packages with required peer dependencies resolve those peers
        // from *above* their own subtree at runtime. Inside the shared
        // global store there is nothing above the entry — Node's upward
        // walk dead-ends in <data>/virtual-store. A package is only safe
        // to share when every required peer resolved to a unique version
        // (then it is wired into the entry's own node_modules and folded
        // into the entry hash); otherwise keep it project-local so the
        // peer resolves through the project root.
        || (!package.peer_dependencies.is_empty() && !resolved_peers.contains_key(id))
}

fn package_has_project_local_source(package: &ResolvedPackage) -> bool {
    let Some(path) = package.tarball.strip_prefix("file://") else {
        return false;
    };

    Path::new(path).is_dir()
}

fn patched_package_ids(projects: &[&Project]) -> BTreeSet<PackageId> {
    projects
        .iter()
        .flat_map(|project| get_patched_dependencies(project).into_keys())
        .filter_map(|key| parse_patch_key(&key))
        .map(|(name, version)| PackageId { name, version })
        .collect()
}

fn shared_package_ids(
    graph: &ResolutionGraph,
    locally_materialized_ids: &BTreeSet<PackageId>,
) -> BTreeSet<PackageId> {
    graph
        .packages
        .keys()
        .filter(|id| !locally_materialized_ids.contains(*id))
        .cloned()
        .collect()
}

pub(crate) fn link_virtual_dependencies(
    virtual_store_paths: &BTreeMap<PackageId, PathBuf>,
    graph: &ResolutionGraph,
) -> Result<()> {
    let package_ids = graph.packages.keys().cloned().collect();
    link_selected_virtual_dependencies(virtual_store_paths, graph, &package_ids)
}

/// Like `link_virtual_dependencies` but scoped to a subset of packages.
/// Used by the linker entry point to skip shared packages whose dep
/// symlinks were already created inside the shared store — for them, the
/// project-view symlink in `<project>/.snpm` is what Node follows, and it
/// lands directly in the shared store where the deps already are.
pub(crate) fn link_selected_virtual_dependencies(
    virtual_store_paths: &BTreeMap<PackageId, PathBuf>,
    graph: &ResolutionGraph,
    package_ids: &BTreeSet<PackageId>,
) -> Result<()> {
    let packages: Vec<_> = package_ids
        .iter()
        .map(|id| {
            graph
                .packages
                .get_key_value(id)
                .ok_or_else(|| SnpmError::GraphMissing {
                    name: id.name.clone(),
                    version: id.version.clone(),
                })
        })
        .collect::<Result<Vec<_>>>()?;

    let resolved_peers = resolve_unique_peers(graph);
    packages
        .par_iter()
        .try_for_each(|(id, package)| -> Result<()> {
            let package_location =
                virtual_store_paths
                    .get(id)
                    .ok_or_else(|| SnpmError::GraphMissing {
                        name: id.name.clone(),
                        version: id.version.clone(),
                    })?;
            let peers = resolved_peers.get(*id);
            wire_dep_symlinks_into(package_location, id, package, peers, virtual_store_paths)
        })?;

    let ids: Vec<PackageId> = package_ids.iter().cloned().collect();
    link_dep_bins_for_packages(virtual_store_paths, graph, &ids);
    Ok(())
}

/// Longest `<name>@<version>` segment emitted before the tail is folded into a
/// hash. Well under the 255-byte limit mainstream filesystems enforce, leaving
/// room for the `-<peer hash>` suffix and the `node_modules/<name>` path nested
/// underneath it.
const MAX_VIRTUAL_SEGMENT_LEN: usize = 120;

/// Builds the `<name>@<version>` directory segment for a virtual store entry.
///
/// Both halves arrive from the resolved graph, and on a lockfile import that is
/// text lifted straight out of a YAML file rather than validated semver - a
/// version holding a path separator would otherwise escape the store. Scoped
/// names keep their ordinary `@scope+pkg` spelling so the common layout is
/// unchanged; anything that has to be rewritten, or is simply too long, carries
/// a hash of the true identity so two packages cannot collapse into one
/// directory.
pub(crate) fn virtual_store_segment(id: &PackageId) -> String {
    let segment = format!("{}@{}", id.name.replace('/', "+"), id.version);

    if segment.len() <= MAX_VIRTUAL_SEGMENT_LEN && segment.chars().all(is_safe_segment_char) {
        return segment;
    }

    let mut hasher = Sha256::new();
    hash_package_id(&mut hasher, id);
    let digest = short_hash(&hasher.finalize());

    // Bounded in bytes, not characters: the limit filesystems enforce is a byte
    // count, and a name of multi-byte characters would otherwise be several
    // times longer than intended.
    let mut head = String::with_capacity(MAX_VIRTUAL_SEGMENT_LEN);
    for character in segment.chars() {
        let safe = if is_safe_segment_char(character) {
            character
        } else {
            '_'
        };
        if head.len() + safe.len_utf8() > MAX_VIRTUAL_SEGMENT_LEN {
            break;
        }
        head.push(safe);
    }

    format!("{head}-{digest}")
}

fn is_safe_segment_char(character: char) -> bool {
    !character.is_control()
        && !matches!(
            character,
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
        )
}

fn virtual_id_dir(virtual_store_dir: &Path, id: &PackageId) -> PathBuf {
    virtual_store_dir.join(virtual_store_segment(id))
}

fn hashed_virtual_id_dir(
    virtual_store_dir: &Path,
    id: &PackageId,
    entry_hashes: Option<&BTreeMap<PackageId, String>>,
) -> PathBuf {
    let segment = virtual_store_segment(id);
    match entry_hashes.and_then(|hashes| hashes.get(id)) {
        Some(hash) => virtual_store_dir.join(format!("{segment}-{hash}")),
        None => virtual_store_dir.join(segment),
    }
}

fn virtual_package_location(virtual_store_dir: &Path, id: &PackageId) -> PathBuf {
    virtual_id_dir(virtual_store_dir, id)
        .join("node_modules")
        .join(&id.name)
}

fn hashed_virtual_package_location(
    virtual_store_dir: &Path,
    id: &PackageId,
    entry_hashes: Option<&BTreeMap<PackageId, String>>,
) -> PathBuf {
    hashed_virtual_id_dir(virtual_store_dir, id, entry_hashes)
        .join("node_modules")
        .join(&id.name)
}

// Note: `.snpm_linked` is no longer written. `virtual_package_ready`
// (presence of `.snpm-package-metadata.json`) is now the warm-hit
// indicator and it's reflinked into every virtual store entry by
// `link_dir`, so a separate marker file is redundant.

fn global_virtual_store_entry_hashes(graph: &ResolutionGraph) -> BTreeMap<PackageId, String> {
    let mut hashes = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    let resolved_peers = resolve_unique_peers(graph);

    for id in graph.packages.keys() {
        compute_global_virtual_store_entry_hash(
            id,
            graph,
            &resolved_peers,
            &mut hashes,
            &mut visiting,
        );
    }

    hashes
}

fn compute_global_virtual_store_entry_hash(
    id: &PackageId,
    graph: &ResolutionGraph,
    resolved_peers: &BTreeMap<PackageId, BTreeMap<String, PackageId>>,
    hashes: &mut BTreeMap<PackageId, String>,
    visiting: &mut BTreeSet<PackageId>,
) -> String {
    if let Some(hash) = hashes.get(id) {
        return hash.clone();
    }

    let mut hasher = Sha256::new();
    hasher.update(b"snpm-global-virtual-store-v2");
    hash_package_id(&mut hasher, id);

    if !visiting.insert(id.clone()) {
        hasher.update(b"cycle");
        let digest = hasher.finalize();
        return short_hash(&digest);
    }

    if let Some(package) = graph.packages.get(id) {
        hasher.update(package.tarball.as_bytes());
        hasher.update([0]);
        if let Some(integrity) = &package.integrity {
            hasher.update(integrity.as_bytes());
        }
        hasher.update([0]);

        for (dep_name, dep_id) in &package.dependencies {
            hasher.update(dep_name.as_bytes());
            hasher.update([0]);
            hash_package_id(&mut hasher, dep_id);
            let dep_hash = compute_global_virtual_store_entry_hash(
                dep_id,
                graph,
                resolved_peers,
                hashes,
                visiting,
            );
            hasher.update(dep_hash.as_bytes());
            hasher.update([0]);
        }

        // Fold resolved peers into the entry identity so the same package
        // used with different peer versions gets distinct shared entries.
        if let Some(peers) = resolved_peers.get(id) {
            for (peer_name, peer_id) in peers {
                hasher.update(b"peer\0");
                hasher.update(peer_name.as_bytes());
                hasher.update([0]);
                hash_package_id(&mut hasher, peer_id);
                let peer_hash = compute_global_virtual_store_entry_hash(
                    peer_id,
                    graph,
                    resolved_peers,
                    hashes,
                    visiting,
                );
                hasher.update(peer_hash.as_bytes());
                hasher.update([0]);
            }
        }
    }

    visiting.remove(id);
    let digest = hasher.finalize();
    let hash = short_hash(&digest);
    hashes.insert(id.clone(), hash.clone());
    hash
}

fn hash_package_id(hasher: &mut Sha256, id: &PackageId) {
    hasher.update(id.name.as_bytes());
    hasher.update([0]);
    hasher.update(id.version.as_bytes());
    hasher.update([0]);
}

fn short_hash(bytes: &[u8]) -> String {
    hex::encode(bytes)[..16].to_string()
}

/// Whether this package is sourced from a local directory rather than a tarball.
fn is_local_source(graph: &ResolutionGraph, id: &PackageId) -> bool {
    graph
        .packages
        .get(id)
        .is_some_and(|package| package.tarball.starts_with("file://"))
}

fn virtual_package_ready(package_location: &Path) -> bool {
    // Fast path: the snpm-written metadata file is a unique fingerprint of
    // a snpm-materialized package. It supersedes the old `.snpm_linked`
    // marker — anything that has the metadata file was materialized by us
    // and is fully wired.
    if package_location.join(PACKAGE_METADATA_FILE).is_file() {
        return true;
    }
    // Legacy compatibility: stores populated by older snpm versions, or
    // fixtures that don't write the metadata file, still count as "ready"
    // if the location is a real, non-empty directory.
    package_location
        .symlink_metadata()
        .ok()
        .is_some_and(|metadata| {
            metadata.is_dir()
                && !metadata.file_type().is_symlink()
                && fs::read_dir(package_location)
                    .ok()
                    .and_then(|mut entries| entries.next())
                    .is_some()
        })
}

fn dependency_state_hash(
    wired: &BTreeMap<&String, &PackageId>,
    virtual_store_paths: &BTreeMap<PackageId, PathBuf>,
) -> Result<String> {
    let mut hasher = Sha256::new();

    for (dep_name, dep_id) in wired {
        let dep_target =
            virtual_store_paths
                .get(*dep_id)
                .ok_or_else(|| SnpmError::GraphMissing {
                    name: dep_id.name.clone(),
                    version: dep_id.version.clone(),
                })?;

        hasher.update(dep_name.as_bytes());
        hasher.update([0]);
        hasher.update(dep_id.name.as_bytes());
        hasher.update([0]);
        hasher.update(dep_id.version.as_bytes());
        hasher.update([0]);
        hasher.update(dep_target.as_os_str().as_encoded_bytes());
        hasher.update([0]);
    }

    Ok(hex::encode(hasher.finalize()))
}

fn dependency_state_matches(
    package_location: &Path,
    package_name: &str,
    expected_hash: &str,
) -> bool {
    let dependency_dir = match package_node_modules(package_location, package_name) {
        Some(path) => path,
        None => return false,
    };
    let state_path = match dependency_state_path(package_location, package_name) {
        Some(path) => path,
        None => return false,
    };
    let Some(state) = read_dependency_state_lossy(&state_path) else {
        return false;
    };

    if state.version != VIRTUAL_DEPENDENCY_STATE_VERSION || state.dependency_hash != expected_hash {
        return false;
    }

    let Ok(metadata) = fs::metadata(&dependency_dir) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let Ok(duration) = modified.duration_since(UNIX_EPOCH) else {
        return false;
    };

    duration.as_secs() == state.directory_seconds
        && duration.subsec_nanos() == state.directory_nanoseconds
}

fn write_dependency_state(
    package_location: &Path,
    package_name: &str,
    dependency_hash: &str,
) -> Result<()> {
    let dependency_dir = package_node_modules(package_location, package_name).ok_or_else(|| {
        SnpmError::Internal {
            reason: format!(
                "virtual package path missing dependency container: {}",
                package_location.display()
            ),
        }
    })?;
    let state_path = dependency_state_path(package_location, package_name).ok_or_else(|| {
        SnpmError::Internal {
            reason: format!(
                "virtual package path missing state directory: {}",
                package_location.display()
            ),
        }
    })?;
    let metadata = fs::metadata(&dependency_dir).map_err(|source| SnpmError::ReadFile {
        path: dependency_dir.clone(),
        source,
    })?;
    let modified = metadata.modified().map_err(|source| SnpmError::ReadFile {
        path: dependency_dir.clone(),
        source,
    })?;
    let duration = modified
        .duration_since(UNIX_EPOCH)
        .map_err(|source| SnpmError::Io {
            path: dependency_dir,
            source: std::io::Error::other(source),
        })?;
    let state = VirtualDependencyState {
        version: VIRTUAL_DEPENDENCY_STATE_VERSION,
        dependency_hash: dependency_hash.to_string(),
        directory_seconds: duration.as_secs(),
        directory_nanoseconds: duration.subsec_nanos(),
    };
    let data = postcard::to_stdvec(&state).map_err(|source| SnpmError::SerializeJson {
        path: state_path.clone(),
        reason: source.to_string(),
    })?;

    fs::write(&state_path, data).map_err(|source| SnpmError::WriteFile {
        path: state_path,
        source,
    })
}

fn read_dependency_state_lossy(path: &Path) -> Option<VirtualDependencyState> {
    let bytes = fs::read(path).ok()?;
    postcard::from_bytes(&bytes).ok()
}

fn remove_dependency_state(package_location: &Path, package_name: &str) {
    if let Some(path) = dependency_state_path(package_location, package_name) {
        fs::remove_file(path).ok();
    }
}

fn dependency_state_path(package_location: &Path, package_name: &str) -> Option<PathBuf> {
    package_node_modules(package_location, package_name)?
        .parent()
        .map(|parent| parent.join(VIRTUAL_DEPENDENCY_STATE_FILE))
}

#[cfg(test)]
mod tests {
    use super::{
        MAX_VIRTUAL_SEGMENT_LEN, dependency_state_hash, dependency_state_matches,
        dependency_state_path, link_virtual_dependencies, local_global_virtual_store_package_ids,
        populate_virtual_store, resolve_unique_peers, virtual_store_segment,
    };
    use crate::Project;
    use crate::Workspace;
    use crate::config::SnpmConfig;
    use crate::linker::fs::package_node_modules;
    use crate::project::{Manifest, ManifestSnpm};
    use crate::resolve::{
        PackageId, ResolutionGraph, ResolutionRoot, ResolvedPackage, RootDependency,
    };
    use crate::workspace::types::WorkspaceConfig;

    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn make_config(data_dir: PathBuf) -> SnpmConfig {
        SnpmConfig {
            cache_dir: data_dir.join("cache"),
            data_dir,
            ..SnpmConfig::for_tests()
        }
    }

    fn make_graph(id: &PackageId) -> ResolutionGraph {
        let pkg = ResolvedPackage {
            optional_dependencies: Default::default(),
            platform: Default::default(),
            id: id.clone(),
            tarball: String::new(),
            integrity: None,
            dependencies: BTreeMap::new(),
            peer_dependencies: BTreeMap::new(),
            bundled_dependencies: None,
            has_bin: false,
            bin: None,
        };

        ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::new(),
            },
            packages: BTreeMap::from([(id.clone(), pkg)]),
        }
    }

    fn make_graph_with_root_dependency(id: &PackageId) -> ResolutionGraph {
        let mut graph = make_graph(id);
        graph.root.dependencies.insert(
            id.name.clone(),
            RootDependency {
                requested: id.version.clone(),
                resolved: id.clone(),
            },
        );
        graph
    }

    fn make_graph_with_transitive_dep(
        root_id: &PackageId,
        child_id: &PackageId,
    ) -> ResolutionGraph {
        let root_pkg = ResolvedPackage {
            optional_dependencies: Default::default(),
            platform: Default::default(),
            id: root_id.clone(),
            tarball: String::new(),
            integrity: None,
            dependencies: BTreeMap::from([("child".to_string(), child_id.clone())]),
            peer_dependencies: BTreeMap::new(),
            bundled_dependencies: None,
            has_bin: false,
            bin: None,
        };
        let child_pkg = ResolvedPackage {
            optional_dependencies: Default::default(),
            platform: Default::default(),
            id: child_id.clone(),
            tarball: String::new(),
            integrity: None,
            dependencies: BTreeMap::new(),
            peer_dependencies: BTreeMap::new(),
            bundled_dependencies: None,
            has_bin: false,
            bin: None,
        };

        ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::new(),
            },
            packages: BTreeMap::from([(root_id.clone(), root_pkg), (child_id.clone(), child_pkg)]),
        }
    }

    fn make_workspace(only_built_dependencies: Vec<String>) -> Workspace {
        Workspace {
            root: PathBuf::from("/tmp/workspace"),
            projects: Vec::new(),
            config: WorkspaceConfig {
                tasks: Default::default(),
                overrides: Default::default(),
                patched_dependencies: Default::default(),
                packages: Vec::new(),
                catalog: BTreeMap::new(),
                catalogs: BTreeMap::new(),
                only_built_dependencies,
                ignored_built_dependencies: Vec::new(),
                disable_global_virtual_store_for_packages: None,
                hoisting: None,
            },
        }
    }

    fn make_project(root: PathBuf) -> Project {
        Project {
            manifest_path: root.join("package.json"),
            root,
            manifest: Manifest {
                name: Some("app".to_string()),
                version: Some("1.0.0".to_string()),
                ..Manifest::default()
            },
        }
    }

    fn write_package(path: &std::path::Path, name: &str, version: &str) {
        fs::create_dir_all(path).unwrap();
        fs::write(
            path.join("package.json"),
            format!(r#"{{"name":"{name}","version":"{version}"}}"#),
        )
        .unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn populate_virtual_store_reuses_shared_packages_across_projects() {
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));

        let id = PackageId {
            name: "left-pad".to_string(),
            version: "1.3.0".to_string(),
        };
        let graph = make_graph(&id);
        let store_path = dir.path().join("store/left-pad");

        fs::create_dir_all(&store_path).unwrap();
        fs::write(
            store_path.join("package.json"),
            r#"{"name":"left-pad","version":"1.3.0"}"#,
        )
        .unwrap();

        let store_paths = BTreeMap::from([(id.clone(), store_path)]);
        let project_one_store = dir.path().join("project-one/.snpm");
        let project_two_store = dir.path().join("project-two/.snpm");

        let project_one = make_project(dir.path().join("project-one"));
        let project_one_paths = populate_virtual_store(
            &project_one_store,
            &graph,
            &store_paths,
            &config,
            None,
            &project_one,
        )
        .unwrap();

        let shared_target = project_one_paths.get(&id).unwrap();
        fs::write(shared_target.join("shared.txt"), "reused").unwrap();

        let project_two = make_project(dir.path().join("project-two"));
        let project_two_paths = populate_virtual_store(
            &project_two_store,
            &graph,
            &store_paths,
            &config,
            None,
            &project_two,
        )
        .unwrap();
        let local_target = project_two_paths.get(&id).unwrap();

        assert!(local_target.join("shared.txt").is_file());
        assert!(
            local_target
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn populate_virtual_store_keeps_script_allowed_packages_local() {
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));

        let id = PackageId {
            name: "esbuild".to_string(),
            version: "1.0.0".to_string(),
        };
        let graph = make_graph(&id);
        let store_path = dir.path().join("store/esbuild");

        fs::create_dir_all(&store_path).unwrap();
        fs::write(
            store_path.join("package.json"),
            r#"{"name":"esbuild","version":"1.0.0","scripts":{"postinstall":"echo build"}}"#,
        )
        .unwrap();

        let store_paths = BTreeMap::from([(id.clone(), store_path)]);
        let workspace = make_workspace(vec!["esbuild".to_string()]);
        let project_store = dir.path().join("project/.snpm");
        let project = make_project(dir.path().join("project"));

        let paths = populate_virtual_store(
            &project_store,
            &graph,
            &store_paths,
            &config,
            Some(&workspace),
            &project,
        )
        .unwrap();
        let local_target = paths.get(&id).unwrap();

        assert!(local_target.is_dir());
        assert!(
            !local_target
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn populate_virtual_store_keeps_configured_root_packages_local() {
        let dir = tempdir().unwrap();
        let mut config = make_config(dir.path().join("data"));
        config
            .disable_global_virtual_store_for_packages
            .insert("vite".to_string());

        let id = PackageId {
            name: "vite".to_string(),
            version: "5.0.0".to_string(),
        };
        let graph = make_graph_with_root_dependency(&id);
        let store_path = dir.path().join("store/vite");

        fs::create_dir_all(&store_path).unwrap();
        fs::write(
            store_path.join("package.json"),
            r#"{"name":"vite","version":"5.0.0"}"#,
        )
        .unwrap();

        let store_paths = BTreeMap::from([(id.clone(), store_path)]);
        let project_store = dir.path().join("project/.snpm");
        let project = make_project(dir.path().join("project"));

        let paths = populate_virtual_store(
            &project_store,
            &graph,
            &store_paths,
            &config,
            None,
            &project,
        )
        .unwrap();
        let local_target = paths.get(&id).unwrap();

        assert!(local_target.is_dir());
        assert!(
            !local_target
                .symlink_metadata()
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn populate_virtual_store_propagates_project_local_sources_to_dependents() {
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));

        let root_id = PackageId {
            name: "parent".to_string(),
            version: "1.0.0".to_string(),
        };
        let child_id = PackageId {
            name: "local-child".to_string(),
            version: "1.0.0".to_string(),
        };
        let mut graph = make_graph_with_transitive_dep(&root_id, &child_id);
        let local_source = dir.path().join("local-child-source");
        fs::create_dir_all(&local_source).unwrap();
        graph.packages.get_mut(&child_id).unwrap().tarball =
            format!("file://{}", local_source.display());

        let root_store = dir.path().join("store/parent");
        let child_store = dir.path().join("store/local-child");
        write_package(&root_store, "parent", "1.0.0");
        write_package(&child_store, "local-child", "1.0.0");

        let store_paths = BTreeMap::from([
            (root_id.clone(), root_store),
            (child_id.clone(), child_store),
        ]);
        let project_store = dir.path().join("project/.snpm");
        let project = make_project(dir.path().join("project"));

        let paths = populate_virtual_store(
            &project_store,
            &graph,
            &store_paths,
            &config,
            None,
            &project,
        )
        .unwrap();

        for id in [&root_id, &child_id] {
            let target = paths.get(id).unwrap();
            assert!(target.is_dir());
            assert!(!target.symlink_metadata().unwrap().file_type().is_symlink());
        }
    }

    #[test]
    fn local_virtual_store_package_ids_include_patched_packages_and_dependents() {
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));

        let root_id = PackageId {
            name: "parent".to_string(),
            version: "1.0.0".to_string(),
        };
        let child_id = PackageId {
            name: "patched-child".to_string(),
            version: "1.0.0".to_string(),
        };
        let graph = make_graph_with_transitive_dep(&root_id, &child_id);
        let mut project = make_project(dir.path().join("project"));
        project.manifest.snpm = Some(ManifestSnpm {
            overrides: BTreeMap::new(),
            patched_dependencies: Some(BTreeMap::from([(
                "patched-child@1.0.0".to_string(),
                "patches/patched-child@1.0.0.patch".to_string(),
            )])),
            publish: None,
        });

        let local_ids = local_global_virtual_store_package_ids(&config, None, &[&project], &graph);

        assert!(local_ids.contains(&child_id));
        assert!(local_ids.contains(&root_id));
    }

    // Build a graph: react-dom (peer: react @ `react_range`) plus the
    // given concrete react versions as sibling packages.
    fn make_peer_graph(react_range: &str, react_versions: &[&str]) -> (ResolutionGraph, PackageId) {
        let react_dom_id = PackageId {
            name: "react-dom".to_string(),
            version: "18.2.0".to_string(),
        };
        let mut graph = make_graph(&react_dom_id);
        graph
            .packages
            .get_mut(&react_dom_id)
            .unwrap()
            .peer_dependencies
            .insert("react".to_string(), react_range.to_string());

        for version in react_versions {
            let react_id = PackageId {
                name: "react".to_string(),
                version: (*version).to_string(),
            };
            graph.packages.insert(
                react_id.clone(),
                ResolvedPackage {
                    optional_dependencies: Default::default(),
                    platform: Default::default(),
                    id: react_id,
                    tarball: String::new(),
                    integrity: None,
                    dependencies: BTreeMap::new(),
                    peer_dependencies: BTreeMap::new(),
                    bundled_dependencies: None,
                    has_bin: false,
                    bin: None,
                },
            );
        }
        (graph, react_dom_id)
    }

    #[test]
    fn package_with_missing_peer_stays_project_local() {
        // No react in the graph: the peer can't be resolved, so react-dom
        // must stay project-local (Node reaches the eventual react via the
        // project root, not the shared store).
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));
        let (graph, react_dom_id) = make_peer_graph("^18.0.0", &[]);

        let project = make_project(dir.path().join("project"));
        let local_ids = local_global_virtual_store_package_ids(&config, None, &[&project], &graph);

        assert!(local_ids.contains(&react_dom_id));
    }

    #[test]
    fn package_with_uniquely_resolved_peer_is_shared() {
        // Exactly one react satisfies the peer range: react-dom's peer is
        // wired into its entry and folded into the entry hash, so it is
        // safe to share globally.
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));
        let (graph, react_dom_id) = make_peer_graph("^18.0.0", &["18.2.0"]);

        let resolved = resolve_unique_peers(&graph);
        assert_eq!(
            resolved.get(&react_dom_id).and_then(|p| p.get("react")),
            Some(&PackageId {
                name: "react".to_string(),
                version: "18.2.0".to_string()
            })
        );

        let project = make_project(dir.path().join("project"));
        let local_ids = local_global_virtual_store_package_ids(&config, None, &[&project], &graph);
        assert!(
            !local_ids.contains(&react_dom_id),
            "a package whose peer resolves uniquely should be shareable"
        );
    }

    #[test]
    fn package_with_multiple_satisfying_peers_picks_highest_and_shares() {
        // Two react versions satisfy the range and neither is a root dep:
        // pick the highest (18.2.0) deterministically and share the entry
        // — the same version the hoisted layout would bind.
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));
        let (graph, react_dom_id) = make_peer_graph("^18.0.0", &["18.1.0", "18.2.0"]);

        let resolved = resolve_unique_peers(&graph);
        assert_eq!(
            resolved.get(&react_dom_id).and_then(|p| p.get("react")),
            Some(&PackageId {
                name: "react".to_string(),
                version: "18.2.0".to_string()
            })
        );

        let project = make_project(dir.path().join("project"));
        let local_ids = local_global_virtual_store_package_ids(&config, None, &[&project], &graph);
        assert!(
            !local_ids.contains(&react_dom_id),
            "a resolvable peer (dominant pick) should let the package share"
        );
    }

    #[test]
    fn peer_resolution_prefers_root_declared_version() {
        // react@17 and react@18 both satisfy react-dom's `*` peer, but the
        // root depends on react@17 — the root's choice must win over the
        // highest version.
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));
        let (mut graph, react_dom_id) = make_peer_graph("*", &["17.0.2", "18.2.0"]);
        let react_17 = PackageId {
            name: "react".to_string(),
            version: "17.0.2".to_string(),
        };
        graph.root.dependencies.insert(
            "react".to_string(),
            RootDependency {
                requested: "^17.0.0".to_string(),
                resolved: react_17.clone(),
            },
        );

        let resolved = resolve_unique_peers(&graph);
        assert_eq!(
            resolved.get(&react_dom_id).and_then(|p| p.get("react")),
            Some(&react_17)
        );
        let _ = config;
    }

    #[test]
    fn peer_that_is_also_a_dependency_does_not_clobber_the_dependency() {
        // A package listing `foo` in BOTH dependencies and peerDependencies
        // must keep its resolved dependency edge (foo@1.0.0). The peer must
        // not be resolved to a different dominant version (foo@2.0.0) and
        // wired over the dependency.
        let foo1 = PackageId {
            name: "foo".to_string(),
            version: "1.0.0".to_string(),
        };
        let foo2 = PackageId {
            name: "foo".to_string(),
            version: "2.0.0".to_string(),
        };
        let p_id = PackageId {
            name: "p".to_string(),
            version: "1.0.0".to_string(),
        };

        let mut graph = make_graph(&p_id);
        {
            let p = graph.packages.get_mut(&p_id).unwrap();
            p.dependencies.insert("foo".to_string(), foo1.clone());
            p.peer_dependencies
                .insert("foo".to_string(), ">=1.0.0".to_string());
        }
        for id in [&foo1, &foo2] {
            graph.packages.insert(
                id.clone(),
                ResolvedPackage {
                    optional_dependencies: Default::default(),
                    platform: Default::default(),
                    id: id.clone(),
                    tarball: String::new(),
                    integrity: None,
                    dependencies: BTreeMap::new(),
                    peer_dependencies: BTreeMap::new(),
                    bundled_dependencies: None,
                    has_bin: false,
                    bin: None,
                },
            );
        }

        let resolved = resolve_unique_peers(&graph);
        // P stays shareable (self-contained for its peer)...
        let peers = resolved
            .get(&p_id)
            .expect("a package whose only peer is also a dependency stays shareable");
        // ...but `foo` is not wired as a peer: the dependency edge provides it.
        assert!(
            !peers.contains_key("foo"),
            "a peer that is also a dependency must not override the dependency edge"
        );
    }

    #[cfg(unix)]
    #[test]
    fn populate_virtual_store_hashes_shared_entries_by_dependency_closure() {
        let dir = tempdir().unwrap();
        let config = make_config(dir.path().join("data"));

        let root_id = PackageId {
            name: "shared-parent".to_string(),
            version: "1.0.0".to_string(),
        };
        let child_one_id = PackageId {
            name: "child".to_string(),
            version: "1.0.0".to_string(),
        };
        let child_two_id = PackageId {
            name: "child".to_string(),
            version: "2.0.0".to_string(),
        };

        let graph_one = make_graph_with_transitive_dep(&root_id, &child_one_id);
        let graph_two = make_graph_with_transitive_dep(&root_id, &child_two_id);

        let root_store = dir.path().join("store/shared-parent");
        let child_one_store = dir.path().join("store/child-one");
        let child_two_store = dir.path().join("store/child-two");
        write_package(&root_store, "shared-parent", "1.0.0");
        write_package(&child_one_store, "child", "1.0.0");
        write_package(&child_two_store, "child", "2.0.0");

        let store_paths_one = BTreeMap::from([
            (root_id.clone(), root_store.clone()),
            (child_one_id.clone(), child_one_store),
        ]);
        let store_paths_two = BTreeMap::from([
            (root_id.clone(), root_store),
            (child_two_id.clone(), child_two_store),
        ]);

        let project_one = make_project(dir.path().join("project-one"));
        let project_two = make_project(dir.path().join("project-two"));
        let paths_one = populate_virtual_store(
            &dir.path().join("project-one/.snpm"),
            &graph_one,
            &store_paths_one,
            &config,
            None,
            &project_one,
        )
        .unwrap();
        let paths_two = populate_virtual_store(
            &dir.path().join("project-two/.snpm"),
            &graph_two,
            &store_paths_two,
            &config,
            None,
            &project_two,
        )
        .unwrap();

        let target_one = fs::read_link(paths_one.get(&root_id).unwrap()).unwrap();
        let target_two = fs::read_link(paths_two.get(&root_id).unwrap()).unwrap();

        assert_ne!(target_one, target_two);
    }

    #[cfg(unix)]
    #[test]
    fn link_virtual_dependencies_reuses_persisted_dependency_state() {
        let dir = tempdir().unwrap();
        let root_id = PackageId {
            name: "dep".to_string(),
            version: "1.0.0".to_string(),
        };
        let child_id = PackageId {
            name: "child".to_string(),
            version: "1.0.0".to_string(),
        };
        let graph = make_graph_with_transitive_dep(&root_id, &child_id);
        let root_location = dir.path().join(".snpm/dep@1.0.0/node_modules/dep");
        let child_location = dir.path().join(".snpm/child@1.0.0/node_modules/child");

        fs::create_dir_all(root_location.join("node_modules")).unwrap();
        fs::create_dir_all(&child_location).unwrap();
        fs::write(root_location.join("package.json"), "{}").unwrap();
        fs::write(child_location.join("package.json"), "{}").unwrap();

        let virtual_store_paths = BTreeMap::from([
            (root_id.clone(), root_location.clone()),
            (child_id.clone(), child_location.clone()),
        ]);

        link_virtual_dependencies(&virtual_store_paths, &graph).unwrap();

        let root_pkg = graph.packages.get(&root_id).unwrap();
        let wired: BTreeMap<&String, &PackageId> = root_pkg.dependencies.iter().collect();
        let dependency_hash = dependency_state_hash(&wired, &virtual_store_paths).unwrap();
        assert!(
            dependency_state_path(&root_location, &root_id.name)
                .unwrap()
                .is_file()
        );
        assert!(dependency_state_matches(
            &root_location,
            &root_id.name,
            &dependency_hash
        ));

        fs::remove_file(
            package_node_modules(&root_location, &root_id.name)
                .unwrap()
                .join("child"),
        )
        .unwrap();

        assert!(!dependency_state_matches(
            &root_location,
            &root_id.name,
            &dependency_hash
        ));
    }

    fn id(name: &str, version: &str) -> PackageId {
        PackageId {
            name: name.to_string(),
            version: version.to_string(),
        }
    }

    #[test]
    fn virtual_store_segment_keeps_the_ordinary_scoped_spelling() {
        assert_eq!(
            virtual_store_segment(&id("lodash", "4.17.21")),
            "lodash@4.17.21"
        );
        assert_eq!(
            virtual_store_segment(&id("@types/node", "20.1.0")),
            "@types+node@20.1.0"
        );
    }

    #[test]
    fn virtual_store_segment_contains_a_traversing_version() {
        // A crafted lockfile can put anything in the version position.
        let segment = virtual_store_segment(&id("evil", "../../../../etc"));

        assert!(!segment.contains('/'), "{segment}");
        assert!(!segment.contains('\\'), "{segment}");
        assert!(segment.starts_with("evil@"), "{segment}");
    }

    #[test]
    fn virtual_store_segment_contains_a_traversing_name() {
        let segment = virtual_store_segment(&id("../../escape", "1.0.0"));

        assert!(!segment.contains('/'), "{segment}");
        assert!(!segment.contains('\\'), "{segment}");
    }

    #[test]
    fn virtual_store_segment_bounds_an_overlong_identity() {
        let segment = virtual_store_segment(&id(&"a".repeat(400), "1.0.0"));

        assert!(
            segment.len() <= MAX_VIRTUAL_SEGMENT_LEN + 17,
            "{}",
            segment.len()
        );
    }

    #[test]
    fn virtual_store_segment_bounds_multi_byte_names_in_bytes() {
        // Truncating by character count would let a name of 4-byte characters
        // reach roughly 500 bytes, past every filesystem's 255-byte limit.
        let segment = virtual_store_segment(&id(&"\u{1F642}".repeat(200), "1.0.0"));

        assert!(
            segment.len() <= MAX_VIRTUAL_SEGMENT_LEN + 17,
            "{}",
            segment.len()
        );
    }

    #[test]
    fn virtual_store_segment_keeps_rewritten_identities_distinct() {
        // Both sanitize to the same visible text; the hash has to separate them.
        let first = virtual_store_segment(&id("pkg", "1.0.0/../a"));
        let second = virtual_store_segment(&id("pkg", "1.0.0\\..\\a"));

        assert_ne!(first, second);
    }

    #[test]
    fn virtual_store_segment_strips_control_characters() {
        let segment = virtual_store_segment(&id("pkg", "1.0.0\r\n"));

        assert!(!segment.contains('\r'), "{segment}");
        assert!(!segment.contains('\n'), "{segment}");
    }
}
