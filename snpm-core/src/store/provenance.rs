//! Provenance of a store entry.
//!
//! The package store is keyed by `<name>/<version>` alone, so an entry says
//! nothing about which registry produced it. With a scoped registry configured,
//! a private `@acme/foo@1.0.0` and a public package of the same name and version
//! claim the same slot, and whichever landed first would be served to everyone
//! afterwards. Recording the integrity that was installed, and checking it on
//! every store hit, is what closes that gap.

use crate::{Result, SnpmError};

use std::fs;
use std::path::{Path, PathBuf};

pub(crate) const COMPLETE_MARKER: &str = ".snpm_complete";

/// What a store hit is worth for a given expected integrity.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum StoreEntry {
    /// No completed entry present; the caller has to materialize one.
    Absent,
    /// An entry is present and nothing contradicts the expected integrity.
    Usable,
    /// An entry is present and was built from different content.
    Conflicting { recorded: String, expected: String },
}

pub(crate) fn marker_path(package_dir: &Path) -> PathBuf {
    package_dir.join(COMPLETE_MARKER)
}

/// Records that `package_dir` holds a complete entry for `integrity`.
///
/// The integrity lives in the completion marker rather than a file of its own
/// so that a half-written entry can never present as complete-but-unattributed.
pub(crate) fn write_complete_marker(package_dir: &Path, integrity: Option<&str>) -> Result<()> {
    let path = marker_path(package_dir);
    fs::write(&path, integrity.unwrap_or("").as_bytes()).map_err(|source| SnpmError::WriteFile {
        path,
        source,
    })
}

pub(crate) fn classify_store_entry(package_dir: &Path, expected: Option<&str>) -> StoreEntry {
    let path = marker_path(package_dir);
    let Ok(recorded) = fs::read_to_string(&path) else {
        return StoreEntry::Absent;
    };

    let recorded = recorded.trim();
    let Some(expected) = expected.map(str::trim).filter(|value| !value.is_empty()) else {
        return StoreEntry::Usable;
    };

    // An entry written before the marker carried an integrity, or by a package
    // source that has none. There is nothing to compare against, so treat it as
    // usable and let the caller backfill.
    if recorded.is_empty() {
        return StoreEntry::Usable;
    }

    if recorded == expected {
        return StoreEntry::Usable;
    }

    // Registries disagree about which digest to publish, and a sha1 `shasum`
    // cannot be compared against a sha512 `integrity`. Only a same-algorithm
    // difference proves the content differs.
    if algorithm_of(recorded) != algorithm_of(expected) {
        return StoreEntry::Usable;
    }

    StoreEntry::Conflicting {
        recorded: recorded.to_string(),
        expected: expected.to_string(),
    }
}

fn algorithm_of(integrity: &str) -> &str {
    integrity.split('-').next().unwrap_or_default()
}

/// Backfills an entry written before the marker carried an integrity, so the
/// next install compares against something.
pub(crate) fn backfill_marker_integrity(package_dir: &Path, integrity: Option<&str>) {
    let Some(integrity) = integrity.map(str::trim).filter(|value| !value.is_empty()) else {
        return;
    };

    let path = marker_path(package_dir);
    if fs::read_to_string(&path).is_ok_and(|recorded| recorded.trim().is_empty()) {
        fs::write(&path, integrity.as_bytes()).ok();
    }
}

pub(crate) fn conflict_error(name: &str, version: &str, recorded: &str, expected: &str) -> SnpmError {
    SnpmError::Internal {
        reason: format!(
            "store entry for {name}@{version} was installed with integrity {recorded}, but this \
             install expects {expected}. Two different packages are claiming the same name and \
             version - check whether a scoped registry is serving a different package than the \
             lockfile records. Run `snpm store prune` to discard the cached entry."
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn absent_without_a_marker() {
        let temp = tempdir().unwrap();
        assert_eq!(
            classify_store_entry(temp.path(), Some("sha512-aaa")),
            StoreEntry::Absent
        );
    }

    #[test]
    fn usable_when_the_integrity_matches() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), Some("sha512-aaa")).unwrap();
        assert_eq!(
            classify_store_entry(temp.path(), Some("sha512-aaa")),
            StoreEntry::Usable
        );
    }

    #[test]
    fn conflicting_when_the_same_algorithm_disagrees() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), Some("sha512-aaa")).unwrap();
        assert!(matches!(
            classify_store_entry(temp.path(), Some("sha512-bbb")),
            StoreEntry::Conflicting { .. }
        ));
    }

    #[test]
    fn usable_when_the_algorithms_cannot_be_compared() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), Some("sha1-aaa")).unwrap();
        assert_eq!(
            classify_store_entry(temp.path(), Some("sha512-bbb")),
            StoreEntry::Usable
        );
    }

    #[test]
    fn usable_for_a_legacy_entry_and_backfilled() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), None).unwrap();

        assert_eq!(
            classify_store_entry(temp.path(), Some("sha512-aaa")),
            StoreEntry::Usable
        );

        backfill_marker_integrity(temp.path(), Some("sha512-aaa"));
        assert!(matches!(
            classify_store_entry(temp.path(), Some("sha512-bbb")),
            StoreEntry::Conflicting { .. }
        ));
    }

    #[test]
    fn usable_when_nothing_is_expected() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), Some("sha512-aaa")).unwrap();
        assert_eq!(classify_store_entry(temp.path(), None), StoreEntry::Usable);
    }

    #[test]
    fn backfill_never_overwrites_a_recorded_integrity() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), Some("sha512-aaa")).unwrap();
        backfill_marker_integrity(temp.path(), Some("sha512-bbb"));

        assert_eq!(
            classify_store_entry(temp.path(), Some("sha512-aaa")),
            StoreEntry::Usable
        );
    }
}
