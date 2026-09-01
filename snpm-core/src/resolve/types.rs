use crate::project::BinField;
use crate::registry::BundledDependencies;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct PackageId {
    pub name: String,
    pub version: String,
}

/// The `os`/`cpu`/`libc` a package declares it runs on.
///
/// Carried on every resolved package so the lockfile can record the platform
/// variants this machine will not install. A lockfile that only lists the
/// resolving machine's variants cannot be installed anywhere else, which is
/// what breaks a macOS developer's lockfile on Linux CI.
///
/// Empty lists mean "no restriction", matching how npm reads a missing field.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformConstraints {
    #[serde(default)]
    pub os: Vec<String>,
    #[serde(default)]
    pub cpu: Vec<String>,
    #[serde(default)]
    pub libc: Vec<String>,
}

impl PlatformConstraints {
    pub fn is_empty(&self) -> bool {
        self.os.is_empty() && self.cpu.is_empty() && self.libc.is_empty()
    }

    /// Whether a package with these constraints can run on this machine.
    pub fn matches_current_platform(&self) -> bool {
        crate::platform::is_compatible_with_libc(&self.os, &self.cpu, &self.libc)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolvedPackage {
    pub id: PackageId,
    pub tarball: String,
    pub integrity: Option<String>,
    pub dependencies: BTreeMap<String, PackageId>,
    pub peer_dependencies: BTreeMap<String, String>,
    pub bundled_dependencies: Option<BundledDependencies>,
    pub has_bin: bool,
    pub bin: Option<BinField>,
    /// Which of `dependencies` were declared optional.
    ///
    /// Optionality belongs to the edge, not the package: the same package can
    /// be a hard requirement of one dependent and optional to another. A
    /// failure only becomes skippable when every edge reaching it is optional.
    #[serde(default)]
    pub optional_dependencies: BTreeSet<String>,
    /// What this package declares it runs on. Default (empty) means anywhere.
    ///
    /// Not skipped when empty: the graph snapshot encodes this struct with
    /// postcard, which is positional, so every field has to be present.
    #[serde(default)]
    pub platform: PlatformConstraints,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RootDependency {
    pub requested: String,
    pub resolved: PackageId,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolutionRoot {
    pub dependencies: BTreeMap<String, RootDependency>,
}

impl ResolvedPackage {
    /// Whether this package should be downloaded and linked on this machine.
    pub fn runs_on_current_platform(&self) -> bool {
        self.platform.matches_current_platform()
    }
}

impl ResolutionGraph {
    /// Packages every one of whose incoming edges is optional.
    ///
    /// A failure to fetch one of these is survivable: nothing that required it
    /// is going to be missing something it declared it needed. A package
    /// reachable by even one required edge is not in this set, even if other
    /// dependents list it as optional.
    ///
    /// Root dependencies count as required unless the root marked them
    /// optional, so a directly-installed package is never silently skipped.
    pub fn optional_only_packages(&self) -> BTreeSet<PackageId> {
        let mut required: BTreeSet<&PackageId> = BTreeSet::new();

        for package in self.packages.values() {
            for (name, id) in &package.dependencies {
                if !package.optional_dependencies.contains(name) {
                    required.insert(id);
                }
            }
        }

        for dependency in self.root.dependencies.values() {
            required.insert(&dependency.resolved);
        }

        self.packages
            .keys()
            .filter(|id| !required.contains(id))
            .cloned()
            .collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResolutionGraph {
    pub root: ResolutionRoot,
    pub packages: BTreeMap<PackageId, ResolvedPackage>,
}

impl ResolutionGraph {
    /// Whether any package is restricted to a platform other than this one.
    ///
    /// Cheap, and true for a minority of projects, so callers use it to skip
    /// rebuilding the graph entirely rather than cloning it on every install.
    pub fn has_foreign_platform_packages(&self) -> bool {
        self.packages
            .values()
            .any(|package| !package.runs_on_current_platform())
    }

    /// The graph with everything this machine cannot run removed, along with
    /// the edges pointing at it.
    ///
    /// The lockfile keeps every platform variant on purpose, so that a
    /// macOS-written lockfile still describes what Linux CI needs to install.
    /// `node_modules` is the opposite: only what runs here belongs in it.
    ///
    /// Only optional dependencies can be dropped this way - a dependency the
    /// package actually requires fails during resolution instead - so removing
    /// these edges cannot leave a required dependency dangling.
    pub fn for_current_platform(&self) -> ResolutionGraph {
        self.retaining(|_, package| package.runs_on_current_platform())
    }

    /// The graph without `dropped`, and without the edges pointing at them.
    ///
    /// Used for optional dependencies that could not be fetched: keeping the
    /// edge would make the linker look for something that was never
    /// materialized.
    pub fn without_packages(&self, dropped: &BTreeSet<PackageId>) -> ResolutionGraph {
        self.retaining(|id, _| !dropped.contains(id))
    }

    fn retaining(&self, keep: impl Fn(&PackageId, &ResolvedPackage) -> bool) -> ResolutionGraph {
        let mut packages: BTreeMap<PackageId, ResolvedPackage> = self
            .packages
            .iter()
            .filter(|(id, package)| keep(id, package))
            .map(|(id, package)| (id.clone(), package.clone()))
            .collect();

        let kept: BTreeSet<PackageId> = packages.keys().cloned().collect();
        for package in packages.values_mut() {
            package
                .dependencies
                .retain(|_, dependency| kept.contains(dependency));
        }

        let mut root = self.root.clone();
        root.dependencies
            .retain(|_, dependency| kept.contains(&dependency.resolved));

        ResolutionGraph { root, packages }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str) -> PackageId {
        PackageId {
            name: name.to_string(),
            version: "1.0.0".to_string(),
        }
    }

    fn package(name: &str, platform: PlatformConstraints) -> ResolvedPackage {
        ResolvedPackage {
            optional_dependencies: Default::default(),
            id: id(name),
            tarball: String::new(),
            integrity: None,
            dependencies: BTreeMap::new(),
            peer_dependencies: BTreeMap::new(),
            bundled_dependencies: None,
            has_bin: false,
            bin: None,
            platform,
        }
    }

    fn foreign() -> PlatformConstraints {
        // A platform no test host can be, so the assertions hold anywhere.
        PlatformConstraints {
            os: vec!["definitely-not-this-os".to_string()],
            ..PlatformConstraints::default()
        }
    }

    fn package_with_deps(name: &str, deps: &[(&str, bool)]) -> ResolvedPackage {
        let mut package = package(name, PlatformConstraints::default());
        for (dep, optional) in deps {
            package.dependencies.insert(dep.to_string(), id(dep));
            if *optional {
                package.optional_dependencies.insert(dep.to_string());
            }
        }
        package
    }

    fn graph_of(packages: Vec<ResolvedPackage>, roots: &[&str]) -> ResolutionGraph {
        ResolutionGraph {
            root: ResolutionRoot {
                dependencies: roots
                    .iter()
                    .map(|name| {
                        (
                            name.to_string(),
                            RootDependency {
                                requested: "^1".to_string(),
                                resolved: id(name),
                            },
                        )
                    })
                    .collect(),
            },
            packages: packages
                .into_iter()
                .map(|package| (package.id.clone(), package))
                .collect(),
        }
    }

    #[test]
    fn a_package_reached_only_by_optional_edges_is_optional() {
        let graph = graph_of(
            vec![
                package_with_deps("app", &[("maybe", true)]),
                package_with_deps("maybe", &[]),
            ],
            &["app"],
        );

        let optional = graph.optional_only_packages();

        assert!(optional.contains(&id("maybe")));
        assert!(
            !optional.contains(&id("app")),
            "a root dependency is required"
        );
    }

    #[test]
    fn one_required_edge_makes_a_package_required() {
        // `shared` is optional to `app` but required by `other`, so a failure
        // to fetch it would leave `other` short of something it declared.
        let graph = graph_of(
            vec![
                package_with_deps("app", &[("shared", true), ("other", false)]),
                package_with_deps("other", &[("shared", false)]),
                package_with_deps("shared", &[]),
            ],
            &["app"],
        );

        assert!(!graph.optional_only_packages().contains(&id("shared")));
    }

    #[test]
    fn dropping_a_package_takes_its_edges_with_it() {
        let graph = graph_of(
            vec![
                package_with_deps("app", &[("maybe", true)]),
                package_with_deps("maybe", &[]),
            ],
            &["app"],
        );

        let pruned = graph.without_packages(&[id("maybe")].into());

        assert!(!pruned.packages.contains_key(&id("maybe")));
        assert!(
            pruned.packages[&id("app")].dependencies.is_empty(),
            "a dangling edge would send the linker looking for it"
        );
    }

    #[test]
    fn no_constraints_means_it_runs_anywhere() {
        assert!(PlatformConstraints::default().matches_current_platform());
        assert!(PlatformConstraints::default().is_empty());
    }

    #[test]
    fn a_foreign_os_does_not_match() {
        assert!(!foreign().matches_current_platform());
        assert!(!foreign().is_empty());
    }

    #[test]
    fn for_current_platform_drops_foreign_packages_and_their_edges() {
        let mut host = package("host", PlatformConstraints::default());
        host.dependencies.insert("native".to_string(), id("native"));

        let graph = ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::from([
                    (
                        "host".to_string(),
                        RootDependency {
                            requested: "^1".to_string(),
                            resolved: id("host"),
                        },
                    ),
                    (
                        "native".to_string(),
                        RootDependency {
                            requested: "^1".to_string(),
                            resolved: id("native"),
                        },
                    ),
                ]),
            },
            packages: BTreeMap::from([
                (id("host"), host),
                (id("native"), package("native", foreign())),
            ]),
        };

        let filtered = graph.for_current_platform();

        assert!(filtered.packages.contains_key(&id("host")));
        assert!(!filtered.packages.contains_key(&id("native")));
        // The edge pointing at the dropped package goes with it, or the linker
        // would look for something that was never materialized.
        assert!(
            filtered.packages[&id("host")].dependencies.is_empty(),
            "dangling dependency edge left behind"
        );
        assert!(!filtered.root.dependencies.contains_key("native"));
        assert!(filtered.root.dependencies.contains_key("host"));
    }

    #[test]
    fn for_current_platform_keeps_a_fully_compatible_graph_intact() {
        let graph = ResolutionGraph {
            root: ResolutionRoot {
                dependencies: BTreeMap::new(),
            },
            packages: BTreeMap::from([(id("a"), package("a", PlatformConstraints::default()))]),
        };

        assert_eq!(graph.for_current_platform().packages.len(), 1);
    }
}
