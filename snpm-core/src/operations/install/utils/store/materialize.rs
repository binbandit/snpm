use crate::console;
use crate::resolve::{PackageId, ResolutionGraph, ResolvedPackage};
use crate::store;
use crate::{Result, SnpmConfig};

use futures::stream::{self, StreamExt};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub async fn materialize_missing_packages(
    config: &SnpmConfig,
    missing: &[ResolvedPackage],
    client: &reqwest::Client,
    optional_only: &BTreeSet<PackageId>,
) -> Result<MaterializedStore> {
    if missing.is_empty() {
        return Ok(MaterializedStore {
            paths: BTreeMap::new(),
            skipped: BTreeSet::new(),
        });
    }

    materialize_packages(
        config,
        missing.iter().cloned(),
        client,
        Some("📦"),
        optional_only,
    )
    .await
}

pub async fn materialize_store(
    config: &SnpmConfig,
    graph: &ResolutionGraph,
    client: &reqwest::Client,
) -> Result<MaterializedStore> {
    let optional_only = graph.optional_only_packages();
    materialize_packages(
        config,
        graph.packages.values().cloned(),
        client,
        None,
        &optional_only,
    )
    .await
}

async fn materialize_packages<I>(
    config: &SnpmConfig,
    packages: I,
    client: &reqwest::Client,
    progress_icon: Option<&'static str>,
    optional_only: &BTreeSet<PackageId>,
) -> Result<MaterializedStore>
where
    I: IntoIterator<Item = ResolvedPackage>,
{
    let mut skipped: BTreeSet<PackageId> = BTreeSet::new();
    // Foreign-platform variants are in the graph so the lockfile can record
    // them; nothing on this machine should fetch them.
    let packages: Vec<_> = packages
        .into_iter()
        .filter(ResolvedPackage::runs_on_current_platform)
        .collect();
    let concurrency = store::store_task_concurrency(config);
    let total = packages.len();
    let progress_count = Arc::new(AtomicUsize::new(0));
    let mut paths = BTreeMap::new();

    let mut results = stream::iter(packages.into_iter().map(|package| {
        let config = config.clone();
        let client = client.clone();
        let count = progress_count.clone();

        async move {
            if let Some(icon) = progress_icon {
                let current = count.fetch_add(1, Ordering::Relaxed) + 1;
                console::progress(icon, &package.id.name, current, total);
            }

            let outcome = store::ensure_package(&config, &package, &client).await;
            (package.id.clone(), outcome)
        }
    }))
    .buffer_unordered(concurrency);

    while let Some((id, outcome)) = results.next().await {
        match outcome {
            Ok(path) => {
                paths.insert(id, path);
            }
            // A package reached only through optional edges may fail to fetch
            // without failing the install; anything else still does.
            Err(error) if optional_only.contains(&id) => {
                console::warn(&format!(
                    "skipping optional dependency {}@{}: {error}",
                    id.name, id.version
                ));
                skipped.insert(id);
            }
            Err(error) => return Err(error),
        }
    }

    Ok(MaterializedStore { paths, skipped })
}

/// What a materialization pass produced: the packages it placed, and the
/// optional ones it could not fetch.
///
/// The skipped set matters to the caller: those packages have to leave the
/// graph too, or the linker looks for something that was never materialized.
pub struct MaterializedStore {
    pub paths: BTreeMap<PackageId, PathBuf>,
    pub skipped: BTreeSet<PackageId>,
}
