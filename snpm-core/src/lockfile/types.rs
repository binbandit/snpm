use crate::project::BinField;
use crate::registry::BundledDependencies;
use crate::resolve::PlatformConstraints;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(super) const LOCKFILE_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockRootDependency {
    pub requested: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub optional: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockRoot {
    pub dependencies: BTreeMap<String, LockRootDependency>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockPackage {
    pub name: String,
    pub version: String,
    pub tarball: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integrity: Option<String>,
    pub dependencies: BTreeMap<String, String>,
    /// Peer ranges declared by this package. Persisted so peer
    /// validation (SNPM_STRICT_PEERS) still has data when a graph is
    /// rebuilt from the lockfile instead of a fresh resolve.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        rename = "peerDependencies"
    )]
    pub peer_dependencies: BTreeMap<String, String>,
    #[serde(
        skip_serializing_if = "Option::is_none",
        rename = "bundledDependencies"
    )]
    pub bundled_dependencies: Option<BundledDependencies>,
    #[serde(default, skip_serializing_if = "is_false", rename = "hasBin")]
    pub has_bin: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bin: Option<BinField>,
    /// Which of `dependencies` this package declared optional. Recorded so a
    /// lockfile-driven install can still tell a missing optional dependency
    /// from a missing required one.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        rename = "optionalDependencies"
    )]
    pub optional_dependencies: BTreeMap<String, String>,
    /// The `os`/`cpu`/`libc` this package declares. Recorded so a lockfile
    /// written on one platform still describes the variants another platform
    /// needs - without it, a macOS lockfile omits every Linux binary.
    #[serde(default, skip_serializing_if = "PlatformConstraints::is_empty")]
    pub platform: PlatformConstraints,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lockfile {
    pub version: u32,
    pub root: LockRoot,
    pub packages: BTreeMap<String, LockPackage>,
}

fn is_false(value: &bool) -> bool {
    !*value
}
