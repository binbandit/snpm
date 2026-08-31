use crate::config::OfflineMode;
use crate::console;
use crate::resolve::types::ResolvedPackage;
use crate::{Result, SnpmConfig, SnpmError};

use std::path::PathBuf;
use std::time::Instant;

use super::filesystem::{package_root_dir, sanitize_name};
use super::local::materialize_local_package;
use super::provenance::{StoreEntry, classify_store_entry, write_complete_marker};
use super::remote::materialize_remote_package;
use super::{PACKAGE_METADATA_FILE, persist_package_metadata};

/// Ensure a package is in the store (Online mode).
pub async fn ensure_package(
    config: &SnpmConfig,
    package: &ResolvedPackage,
    client: &reqwest::Client,
) -> Result<PathBuf> {
    ensure_package_with_offline(config, package, client, config.offline_mode).await
}

/// Ensure a package is in the store, respecting offline mode.
pub async fn ensure_package_with_offline(
    config: &SnpmConfig,
    package: &ResolvedPackage,
    client: &reqwest::Client,
    offline_mode: OfflineMode,
) -> Result<PathBuf> {
    let start = Instant::now();
    let package_dir = package_dir(config, package);
    let integrity = package.integrity.as_deref();

    // A `file:` source is a live working directory, not an immutable tarball.
    // Its completion marker says an earlier copy finished, which is no evidence
    // the copy still matches. This is only reached once the integrity state has
    // already noticed the change, so it re-copies when something moved rather
    // than on every install.
    if package.tarball.starts_with("file://") {
        return materialize_local(config, package, &package_dir, start).await;
    }

    match classify_store_entry(&package_dir, integrity) {
        StoreEntry::Absent => {}
        StoreEntry::Conflicting { recorded, expected } => {
            return Err(SnpmError::StoreIntegrityConflict {
                name: package.id.name.clone(),
                version: package.id.version.clone(),
                recorded,
                expected,
            });
        }
        StoreEntry::Unattributed => {
            // Written before the marker carried an integrity. An entry is only
            // classified this way when one is expected, so adopt it and the
            // next install has something to compare against.
            write_complete_marker(&package_dir, integrity)?;
            return Ok(store_hit(package, &package_dir));
        }
        StoreEntry::Usable => return Ok(store_hit(package, &package_dir)),
    }

    if matches!(offline_mode, OfflineMode::Offline) {
        return Err(SnpmError::OfflineRequired {
            resource: format!("package {}@{}", package.id.name, package.id.version),
        });
    }

    console::verbose(&format!(
        "store miss: {}@{}; downloading from {}",
        package.id.name, package.id.version, package.tarball
    ));

    if package.tarball.starts_with("file://") {
        materialize_local_package(package, &package_dir).await?;
    } else {
        materialize_remote_package(config, package, client, &package_dir).await?;
    }

    write_complete_marker(&package_dir, integrity)?;

    let root = package_root_dir(&package_dir);
    if let Err(error) = persist_package_metadata(&package_dir, &root) {
        console::verbose(&format!(
            "failed to write package metadata for {}@{}: {}",
            package.id.name, package.id.version, error
        ));
    }
    console::verbose(&format!(
        "ensure_package complete for {}@{} in {:.3}s (root={})",
        package.id.name,
        package.id.version,
        start.elapsed().as_secs_f64(),
        root.display()
    ));

    Ok(root)
}

/// Re-copy a `file:` dependency from its source directory, replacing whatever
/// the store already holds.
async fn materialize_local(
    config: &SnpmConfig,
    package: &ResolvedPackage,
    package_dir: &std::path::Path,
    start: Instant,
) -> Result<PathBuf> {
    let _ = config;
    if package_dir.exists() {
        std::fs::remove_dir_all(package_dir).ok();
    }

    materialize_local_package(package, package_dir).await?;
    write_complete_marker(package_dir, package.integrity.as_deref())?;

    let root = package_root_dir(package_dir);
    if let Err(error) = persist_package_metadata(package_dir, &root) {
        console::verbose(&format!(
            "failed to write package metadata for {}@{}: {}",
            package.id.name, package.id.version, error
        ));
    }
    console::verbose(&format!(
        "re-copied local package {}@{} in {:.3}s (root={})",
        package.id.name,
        package.id.version,
        start.elapsed().as_secs_f64(),
        root.display()
    ));

    Ok(root)
}

fn store_hit(package: &ResolvedPackage, package_dir: &std::path::Path) -> PathBuf {
    let root = package_root_dir(package_dir);
    if let Err(error) = backfill_package_metadata(package_dir, &root) {
        console::verbose(&format!(
            "failed to backfill package metadata for {}@{}: {}",
            package.id.name, package.id.version, error
        ));
    }
    console::verbose(&format!(
        "store hit: {}@{} ({})",
        package.id.name,
        package.id.version,
        root.display()
    ));
    root
}

fn package_dir(config: &SnpmConfig, package: &ResolvedPackage) -> PathBuf {
    config
        .packages_dir()
        .join(sanitize_name(&package.id.name))
        .join(&package.id.version)
}

fn backfill_package_metadata(
    package_dir: &std::path::Path,
    package_root: &std::path::Path,
) -> Result<()> {
    let root_metadata = package_root.join(PACKAGE_METADATA_FILE);
    let store_metadata = package_dir.join(PACKAGE_METADATA_FILE);
    let store_metadata_present = package_dir == package_root || store_metadata.is_file();

    if root_metadata.is_file() && store_metadata_present {
        return Ok(());
    }

    persist_package_metadata(package_dir, package_root)
}
