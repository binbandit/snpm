//! Crash-safe file replacement.
//!
//! Writing a file in place leaves a window where a reader - or a second snpm
//! process - sees a half-written file. For an internal cache that costs a
//! rebuild; for `snpm-lock.yaml`, which users commit, it costs a corrupt
//! lockfile. Writing to a sibling temporary and renaming closes the window,
//! because rename within a directory is atomic.

use crate::{Result, SnpmError};

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Distinguishes concurrent writers inside one process. The pid alone is not
/// enough: two threads writing the same file would otherwise pick the same
/// temporary name and clobber each other.
static NEXT_WRITE_ID: AtomicU64 = AtomicU64::new(0);

/// Replaces `path` with `contents`, atomically.
///
/// The temporary lives beside the destination so the rename stays within one
/// filesystem; a temp directory elsewhere would turn it into a copy and give
/// the guarantee up.
pub(crate) fn write(path: &Path, contents: &[u8]) -> Result<()> {
    let parent = path.parent().ok_or_else(|| SnpmError::Internal {
        reason: format!(
            "cannot write a file with no parent directory: {}",
            path.display()
        ),
    })?;

    fs::create_dir_all(parent).map_err(|source| SnpmError::WriteFile {
        path: parent.to_path_buf(),
        source,
    })?;

    let temporary = temporary_path(path, parent);
    fs::write(&temporary, contents).map_err(|source| SnpmError::WriteFile {
        path: temporary.clone(),
        source,
    })?;

    match fs::rename(&temporary, path) {
        Ok(()) => Ok(()),
        Err(source) => {
            fs::remove_file(&temporary).ok();
            Err(SnpmError::WriteFile {
                path: path.to_path_buf(),
                source,
            })
        }
    }
}

fn temporary_path(path: &Path, parent: &Path) -> PathBuf {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());

    parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        NEXT_WRITE_ID.fetch_add(1, Ordering::Relaxed)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn replaces_the_destination() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("out.txt");

        write(&path, b"first").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "first");

        write(&path, b"second").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");
    }

    #[test]
    fn leaves_no_temporary_behind() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("out.txt"), b"body").unwrap();

        let leftovers: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".tmp"))
            .collect();

        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    #[test]
    fn concurrent_writers_do_not_share_a_temporary_name() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("out.txt");

        let first = temporary_path(&path, dir.path());
        let second = temporary_path(&path, dir.path());

        assert_ne!(first, second);
    }
}
