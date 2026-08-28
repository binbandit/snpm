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
    /// Present, and nothing contradicts the expected integrity.
    Usable,
    /// Present, but written before the marker carried an integrity. Usable, and
    /// worth backfilling so the next install has something to compare against.
    Unattributed,
    /// Present, and built from different content.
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
    fs::write(&path, normalized(integrity).unwrap_or("").as_bytes())
        .map_err(|source| SnpmError::WriteFile { path, source })
}

pub(crate) fn classify_store_entry(package_dir: &Path, expected: Option<&str>) -> StoreEntry {
    let Ok(recorded) = fs::read_to_string(marker_path(package_dir)) else {
        return StoreEntry::Absent;
    };

    let recorded = recorded.trim();
    let Some(expected) = normalized(expected) else {
        return StoreEntry::Usable;
    };

    if recorded.is_empty() {
        return StoreEntry::Unattributed;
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

fn normalized(integrity: Option<&str>) -> Option<&str> {
    integrity.map(str::trim).filter(|value| !value.is_empty())
}

fn algorithm_of(integrity: &str) -> &str {
    integrity.split('-').next().unwrap_or_default()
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
    fn legacy_entry_is_unattributed_and_still_usable() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), None).unwrap();

        assert_eq!(
            classify_store_entry(temp.path(), Some("sha512-aaa")),
            StoreEntry::Unattributed
        );
    }

    #[test]
    fn a_backfilled_entry_then_detects_a_conflict() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), None).unwrap();
        write_complete_marker(temp.path(), Some("sha512-aaa")).unwrap();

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
    fn whitespace_around_an_integrity_does_not_create_a_conflict() {
        let temp = tempdir().unwrap();
        write_complete_marker(temp.path(), Some("  sha512-aaa  ")).unwrap();
        assert_eq!(
            classify_store_entry(temp.path(), Some("sha512-aaa")),
            StoreEntry::Usable
        );
    }
}
