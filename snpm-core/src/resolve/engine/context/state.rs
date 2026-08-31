use super::super::super::types::{PackageId, ResolvedPackage};
use crate::registry::RegistryPackage;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock, Semaphore};

type PackageMap = BTreeMap<PackageId, ResolvedPackage>;
type PackageCache = BTreeMap<String, Arc<RegistryPackage>>;
type PackageFetchLocks = BTreeMap<String, Arc<Mutex<()>>>;

#[derive(Clone)]
pub(crate) struct ResolverState {
    pub(super) packages: Arc<Mutex<PackageMap>>,
    pub(super) package_cache: Arc<RwLock<PackageCache>>,
    pub(super) package_fetch_locks: Arc<Mutex<PackageFetchLocks>>,
    pub(super) prefetched_registry_keys: Arc<Mutex<BTreeSet<String>>>,
    /// Deprecation notices seen while resolving, keyed by `name@version` so a
    /// package reached through several paths is reported once.
    pub(super) deprecations: Arc<Mutex<BTreeMap<String, String>>>,
    pub(super) registry_semaphore: Arc<Semaphore>,
}

impl ResolverState {
    pub(crate) fn new(concurrency: usize) -> Self {
        Self {
            packages: Arc::new(Mutex::new(PackageMap::new())),
            package_cache: Arc::new(RwLock::new(PackageCache::new())),
            package_fetch_locks: Arc::new(Mutex::new(PackageFetchLocks::new())),
            prefetched_registry_keys: Arc::new(Mutex::new(BTreeSet::new())),
            deprecations: Arc::new(Mutex::new(BTreeMap::new())),
            registry_semaphore: Arc::new(Semaphore::new(concurrency)),
        }
    }

    pub(crate) async fn take_packages(&self) -> PackageMap {
        let mut packages = self.packages.lock().await;
        std::mem::take(&mut *packages)
    }

    pub(crate) async fn record_deprecation(&self, id: &PackageId, message: &str) {
        let message = message.trim();
        if message.is_empty() {
            return;
        }
        self.deprecations
            .lock()
            .await
            .insert(format!("{}@{}", id.name, id.version), message.to_string());
    }

    pub(crate) async fn take_deprecations(&self) -> BTreeMap<String, String> {
        let mut deprecations = self.deprecations.lock().await;
        std::mem::take(&mut *deprecations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str, version: &str) -> PackageId {
        PackageId {
            name: name.to_string(),
            version: version.to_string(),
        }
    }

    #[tokio::test]
    async fn a_package_reached_twice_is_reported_once() {
        let state = ResolverState::new(4);
        state
            .record_deprecation(&id("request", "2.88.2"), "no longer supported")
            .await;
        state
            .record_deprecation(&id("request", "2.88.2"), "no longer supported")
            .await;

        let deprecations = state.take_deprecations().await;

        assert_eq!(deprecations.len(), 1);
        assert_eq!(
            deprecations.get("request@2.88.2").map(String::as_str),
            Some("no longer supported")
        );
    }

    #[tokio::test]
    async fn versions_are_reported_separately() {
        let state = ResolverState::new(4);
        state.record_deprecation(&id("uuid", "3.4.0"), "old").await;
        state
            .record_deprecation(&id("uuid", "7.0.0"), "also old")
            .await;

        assert_eq!(state.take_deprecations().await.len(), 2);
    }

    #[tokio::test]
    async fn an_empty_message_is_not_a_deprecation() {
        // npm publishes `"deprecated": ""` on packages that were un-deprecated.
        let state = ResolverState::new(4);
        state.record_deprecation(&id("fine", "1.0.0"), "   ").await;

        assert!(state.take_deprecations().await.is_empty());
    }

    #[tokio::test]
    async fn taking_them_clears_the_channel() {
        let state = ResolverState::new(4);
        state.record_deprecation(&id("x", "1.0.0"), "gone").await;

        assert_eq!(state.take_deprecations().await.len(), 1);
        assert!(state.take_deprecations().await.is_empty());
    }
}
