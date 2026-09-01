use super::super::engine::{RegistryPrefetchRequest, ResolverContext};
use super::super::query::build_dep_request;
use super::super::source::{normalize_dependency_range, protocol_from_range};
use super::super::types::PackageId;
use crate::SnpmError;
use crate::registry::RegistryVersion;

use futures::future::{join, join_all};
use std::collections::{BTreeMap, BTreeSet};

use super::PlatformPolicy;
use super::metadata::bundled_dependency_names;

impl<'a> ResolverContext<'a> {
    pub(super) async fn prefetch_dependency_frontier(&self, version_meta: &RegistryVersion) {
        let bundled = bundled_dependency_names(version_meta);
        let mut requests = BTreeMap::new();

        for (name, range) in &version_meta.dependencies {
            if bundled.contains(name) {
                continue;
            }

            let range = normalize_dependency_range(&version_meta.dist.tarball, range);
            let protocol = protocol_from_range(&range);
            let request = build_dep_request(
                name,
                &range,
                &protocol,
                self.overrides,
                self.workspace_sources,
            );
            let cache_key = format!("{}:{}", request.protocol.name, request.source);
            requests
                .entry(cache_key.clone())
                .or_insert(RegistryPrefetchRequest {
                    cache_key,
                    source: request.source,
                    protocol: request.protocol,
                });
        }

        for (name, range) in &version_meta.optional_dependencies {
            if bundled.contains(name) {
                continue;
            }

            let protocol = protocol_from_range(range);
            let request = build_dep_request(
                name,
                range,
                &protocol,
                self.overrides,
                self.workspace_sources,
            );
            let cache_key = format!("{}:{}", request.protocol.name, request.source);
            requests
                .entry(cache_key.clone())
                .or_insert(RegistryPrefetchRequest {
                    cache_key,
                    source: request.source,
                    protocol: request.protocol,
                });
        }

        for request in requests.into_values() {
            self.schedule_registry_prefetch(request).await;
        }
    }

    pub(super) async fn resolve_dependencies(
        &self,
        package_id: &PackageId,
        version_meta: &RegistryVersion,
    ) -> crate::Result<ResolvedDependencies> {
        let bundled = bundled_dependency_names(version_meta);
        let (required, optional) = join(
            self.resolve_required_dependencies(package_id, version_meta, &bundled),
            self.resolve_optional_dependencies(package_id, version_meta, &bundled),
        )
        .await;

        let mut dependencies = required?;
        let mut optional_names = BTreeSet::new();
        for (name, id) in optional {
            optional_names.insert(name.clone());
            dependencies.insert(name, id);
        }

        Ok(ResolvedDependencies {
            dependencies,
            optional: optional_names,
        })
    }

    async fn resolve_required_dependencies(
        &self,
        package_id: &PackageId,
        version_meta: &RegistryVersion,
        bundled: &BTreeSet<String>,
    ) -> crate::Result<BTreeMap<String, PackageId>> {
        let mut futures = Vec::new();
        let parent_id = package_id.to_owned();

        for (name, range) in &version_meta.dependencies {
            if bundled.contains(name) || version_meta.optional_dependencies.contains_key(name) {
                continue;
            }

            let context = self.clone();
            let parent_id = parent_id.clone();
            let name = name.clone();
            let range = normalize_dependency_range(&version_meta.dist.tarball, range);
            let protocol = protocol_from_range(&range);

            futures.push(async move {
                let id = context
                    .resolve_package(&name, &range, &protocol, Some(&parent_id))
                    .await?;
                Ok::<(String, PackageId), SnpmError>((name, id))
            });
        }

        let mut dependencies = BTreeMap::new();
        for result in join_all(futures).await {
            let (name, id) = result?;
            dependencies.insert(name, id);
        }

        Ok(dependencies)
    }

    async fn resolve_optional_dependencies(
        &self,
        package_id: &PackageId,
        version_meta: &RegistryVersion,
        bundled: &BTreeSet<String>,
    ) -> Vec<(String, PackageId)> {
        let mut futures = Vec::new();
        let parent_id = package_id.to_owned();

        for (name, range) in &version_meta.optional_dependencies {
            if bundled.contains(name) {
                continue;
            }

            let context = self.clone();
            let parent_id = parent_id.clone();
            let name = name.clone();
            let range = range.clone();
            let protocol = protocol_from_range(&range);

            futures.push(async move {
                // Resolved even when it cannot run here: dropping it is what
                // made a lockfile only installable on the machine that wrote
                // it. The linker filters by platform later.
                match context
                    .resolve_package_with_platform_policy(
                        &name,
                        &range,
                        &protocol,
                        Some(&parent_id),
                        PlatformPolicy::RecordForOtherPlatforms,
                    )
                    .await
                {
                    Ok(id) => Some((name, id)),
                    Err(_) => None,
                }
            });
        }

        join_all(futures).await.into_iter().flatten().collect()
    }
}

/// A package's resolved edges, with the optional ones named.
///
/// They travel together because optionality is a property of the edge: the
/// dependency map alone cannot say whether a missing package is fatal.
pub(super) struct ResolvedDependencies {
    pub dependencies: BTreeMap<String, PackageId>,
    pub optional: BTreeSet<String>,
}
