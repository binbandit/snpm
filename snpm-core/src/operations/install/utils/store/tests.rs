use super::check_store_cache;
use crate::config::SnpmConfig;
use crate::resolve::{PackageId, ResolutionGraph, ResolutionRoot, ResolvedPackage};
use crate::store::persist_store_residency_index;

use std::collections::BTreeMap;
use tempfile::tempdir;

fn make_config() -> SnpmConfig {
    SnpmConfig::for_tests()
}

#[test]
fn check_store_cache_uses_detected_package_root() {
    let dir = tempdir().unwrap();
    let packages_dir = dir.path().join("data/packages");
    let store_dir = packages_dir.join("@types_body-parser/1.19.6");
    let package_root = store_dir.join("body-parser");

    std::fs::create_dir_all(&package_root).unwrap();
    std::fs::write(package_root.join("package.json"), "{}").unwrap();
    std::fs::write(store_dir.join(".snpm_complete"), "").unwrap();

    let mut config = make_config();
    config.data_dir = dir.path().join("data");

    let id = PackageId {
        name: "@types/body-parser".to_string(),
        version: "1.19.6".to_string(),
    };
    let pkg = ResolvedPackage {
        optional_dependencies: Default::default(),
        platform: Default::default(),
        id: id.clone(),
        tarball: "https://example.com/types-body-parser.tgz".to_string(),
        integrity: None,
        dependencies: BTreeMap::new(),
        peer_dependencies: BTreeMap::new(),
        bundled_dependencies: None,
        has_bin: false,
        bin: None,
    };
    let graph = ResolutionGraph {
        root: ResolutionRoot {
            dependencies: BTreeMap::new(),
        },
        packages: BTreeMap::from([(id.clone(), pkg)]),
    };

    let cache = check_store_cache(&config, &graph);
    assert!(cache.missing.is_empty());
    assert_eq!(cache.cached.get(&id), Some(&package_root));
}

#[test]
fn check_store_cache_uses_store_residency_index_when_present() {
    let dir = tempdir().unwrap();
    let packages_dir = dir.path().join("data/packages");
    let store_dir = packages_dir.join("@types_body-parser/1.19.6");
    let package_root = store_dir.join("package");

    std::fs::create_dir_all(&package_root).unwrap();
    std::fs::write(package_root.join("package.json"), "{}").unwrap();
    std::fs::write(store_dir.join(".snpm_complete"), "").unwrap();

    let mut config = make_config();
    config.data_dir = dir.path().join("data");

    let id = PackageId {
        name: "@types/body-parser".to_string(),
        version: "1.19.6".to_string(),
    };
    persist_store_residency_index(
        &config,
        &BTreeMap::from([(id.clone(), package_root.clone())]),
    )
    .unwrap();

    let pkg = ResolvedPackage {
        optional_dependencies: Default::default(),
        platform: Default::default(),
        id: id.clone(),
        tarball: "https://example.com/types-body-parser.tgz".to_string(),
        integrity: None,
        dependencies: BTreeMap::new(),
        peer_dependencies: BTreeMap::new(),
        bundled_dependencies: None,
        has_bin: false,
        bin: None,
    };
    let graph = ResolutionGraph {
        root: ResolutionRoot {
            dependencies: BTreeMap::new(),
        },
        packages: BTreeMap::from([(id.clone(), pkg)]),
    };

    let cache = check_store_cache(&config, &graph);
    assert!(cache.missing.is_empty());
    assert_eq!(cache.cached.get(&id), Some(&package_root));
}

/// Builds a store entry that was completed with `recorded_integrity`, then asks
/// the cache for the same name and version with `expected_integrity`.
fn check_cache_for_conflicting_entry(
    recorded_integrity: &str,
    expected_integrity: Option<&str>,
) -> (tempfile::TempDir, SnpmConfig, ResolutionGraph, PackageId) {
    let dir = tempdir().unwrap();
    let packages_dir = dir.path().join("data/packages");
    let store_dir = packages_dir.join("left-pad/1.0.0");
    let package_root = store_dir.join("package");

    std::fs::create_dir_all(&package_root).unwrap();
    std::fs::write(package_root.join("package.json"), "{}").unwrap();
    std::fs::write(store_dir.join(".snpm_complete"), recorded_integrity).unwrap();

    let mut config = make_config();
    config.data_dir = dir.path().join("data");

    let id = PackageId {
        name: "left-pad".to_string(),
        version: "1.0.0".to_string(),
    };
    let pkg = ResolvedPackage {
        optional_dependencies: Default::default(),
        platform: Default::default(),
        id: id.clone(),
        tarball: "https://example.com/left-pad.tgz".to_string(),
        integrity: expected_integrity.map(str::to_string),
        dependencies: BTreeMap::new(),
        peer_dependencies: BTreeMap::new(),
        bundled_dependencies: None,
        has_bin: false,
        bin: None,
    };
    let graph = ResolutionGraph {
        root: ResolutionRoot {
            dependencies: BTreeMap::new(),
        },
        packages: BTreeMap::from([(id.clone(), pkg)]),
    };

    (dir, config, graph, id)
}

#[test]
fn check_store_cache_rejects_an_entry_built_from_different_content() {
    // A private `left-pad@1.0.0` already in the store must not be served to a
    // project whose lockfile records the public package's integrity.
    let (_dir, config, graph, id) =
        check_cache_for_conflicting_entry("sha512-private", Some("sha512-public"));

    let cache = check_store_cache(&config, &graph);

    assert!(!cache.cached.contains_key(&id));
    assert_eq!(cache.missing.len(), 1);
}

#[test]
fn check_store_cache_accepts_a_matching_entry() {
    let (_dir, config, graph, id) =
        check_cache_for_conflicting_entry("sha512-public", Some("sha512-public"));

    let cache = check_store_cache(&config, &graph);

    assert!(cache.missing.is_empty());
    assert!(cache.cached.contains_key(&id));
}

#[test]
fn check_store_cache_routes_a_legacy_entry_through_ensure_package() {
    // An entry predating the recorded integrity is reported as a miss so
    // `ensure_package` can backfill it. That path does not re-download: it sees
    // the completion marker, adopts the expected integrity and returns the hit.
    let (_dir, config, graph, id) = check_cache_for_conflicting_entry("", Some("sha512-public"));

    let cache = check_store_cache(&config, &graph);

    assert!(!cache.cached.contains_key(&id));
    assert_eq!(cache.missing.len(), 1);
}
