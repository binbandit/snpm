use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

/// Tri-state knowledge about whether a link primitive works for a
/// specific `(source_fs, dest_fs)` pair within this process.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Probe {
    #[default]
    Untested,
    Capable,
    Incapable,
}

#[derive(Debug, Clone, Copy, Default)]
struct Capabilities {
    reflink: Probe,
    hardlink: Probe,
}

fn key_for(from: &Path, to: &Path) -> io::Result<(u64, u64)> {
    Ok((device_id(from)?, device_id_for_create(to)?))
}

#[cfg(unix)]
fn device_id(path: &Path) -> io::Result<u64> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).map(|metadata| metadata.dev())
}

/// The destination may not exist yet, so stat the deepest existing ancestor to
/// learn which filesystem the new file would land on.
#[cfg(unix)]
fn device_id_for_create(path: &Path) -> io::Result<u64> {
    let mut current = path;
    loop {
        match device_id(current) {
            Ok(id) => return Ok(id),
            Err(error) => match current.parent() {
                Some(parent) => current = parent,
                None => return Err(error),
            },
        }
    }
}

#[cfg(not(unix))]
fn device_id(_path: &Path) -> io::Result<u64> {
    Ok(0)
}

#[cfg(not(unix))]
fn device_id_for_create(_path: &Path) -> io::Result<u64> {
    Ok(0)
}

/// Memo of which link primitives work for a given `(source_fs, dest_fs)` pair.
///
/// Owning the state rather than reaching for statics is what makes this
/// testable: a test constructs its own instance instead of racing every other
/// test in the process for one global.
struct LinkCapabilities {
    /// "Any reflink failure has been observed." While false the cache is empty
    /// in the worst case, so `reflink_likely` short-circuits without stat-ing
    /// either path. That is the whole point: on a filesystem where reflink
    /// always works the memo costs nothing. After the first failure we start
    /// paying the stat + Mutex, but only then, and only for that primitive.
    any_reflink_failure: AtomicBool,
    any_hardlink_failure: AtomicBool,
    /// Keyed by device-id pair rather than globally, so a reflink failure
    /// across filesystems does not poison reflink within them: a project with
    /// its cache on one filesystem and `node_modules` on another can still
    /// reflink within each.
    cache: OnceLock<Mutex<HashMap<(u64, u64), Capabilities>>>,
}

impl LinkCapabilities {
    const fn new() -> Self {
        Self {
            any_reflink_failure: AtomicBool::new(false),
            any_hardlink_failure: AtomicBool::new(false),
            cache: OnceLock::new(),
        }
    }

    fn cache(&self) -> &Mutex<HashMap<(u64, u64), Capabilities>> {
        self.cache.get_or_init(|| Mutex::new(HashMap::new()))
    }

    fn likely(&self, seen_failure: &AtomicBool, from: &Path, to: &Path, reflink: bool) -> bool {
        if !seen_failure.load(Ordering::Relaxed) {
            return true;
        }
        match key_for(from, to) {
            Ok(key) => {
                let cache = self.cache().lock().unwrap();
                cache
                    .get(&key)
                    .map(|caps| {
                        let probe = if reflink { caps.reflink } else { caps.hardlink };
                        probe != Probe::Incapable
                    })
                    .unwrap_or(true)
            }
            Err(_) => true,
        }
    }

    fn record(
        &self,
        seen_failure: &AtomicBool,
        from: &Path,
        to: &Path,
        succeeded: bool,
        reflink: bool,
    ) {
        // Nothing to do on success while no failure has ever been seen: the
        // cache is only consulted after a failure, and writing `Capable` for
        // every successful link would burn the Mutex this exists to avoid.
        if succeeded && !seen_failure.load(Ordering::Relaxed) {
            return;
        }
        let Ok(key) = key_for(from, to) else {
            return;
        };
        if !succeeded {
            seen_failure.store(true, Ordering::Relaxed);
        }
        let mut cache = self.cache().lock().unwrap();
        let caps = cache.entry(key).or_default();
        let probe = if succeeded {
            Probe::Capable
        } else {
            Probe::Incapable
        };
        if reflink {
            caps.reflink = probe;
        } else {
            caps.hardlink = probe;
        }
    }

    fn reflink_likely(&self, from: &Path, to: &Path) -> bool {
        self.likely(&self.any_reflink_failure, from, to, true)
    }

    fn record_reflink_outcome(&self, from: &Path, to: &Path, succeeded: bool) {
        self.record(&self.any_reflink_failure, from, to, succeeded, true);
    }

    fn hardlink_likely(&self, from: &Path, to: &Path) -> bool {
        self.likely(&self.any_hardlink_failure, from, to, false)
    }

    fn record_hardlink_outcome(&self, from: &Path, to: &Path, succeeded: bool) {
        self.record(&self.any_hardlink_failure, from, to, succeeded, false);
    }
}

static GLOBAL: LinkCapabilities = LinkCapabilities::new();

/// Whether a reflink is worth attempting for this `(src_fs, dst_fs)` pair:
/// true when a previous attempt succeeded or none has been made, false only
/// after a recorded failure, where the caller should go straight to the
/// fallback.
pub(crate) fn reflink_likely(from: &Path, to: &Path) -> bool {
    GLOBAL.reflink_likely(from, to)
}

pub(crate) fn record_reflink_outcome(from: &Path, to: &Path, succeeded: bool) {
    GLOBAL.record_reflink_outcome(from, to, succeeded);
}

pub(crate) fn hardlink_likely(from: &Path, to: &Path) -> bool {
    GLOBAL.hardlink_likely(from, to)
}

pub(crate) fn record_hardlink_outcome(from: &Path, to: &Path, succeeded: bool) {
    GLOBAL.record_hardlink_outcome(from, to, succeeded);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::tempdir;

    /// Each test drives its own instance, so nothing here depends on what the
    /// rest of the suite has recorded on the process-wide one.
    fn fixture() -> (tempfile::TempDir, LinkCapabilities, PathBuf, PathBuf) {
        let dir = tempdir().unwrap();
        let from = dir.path().join("from.txt");
        let to = dir.path().join("to.txt");
        fs::write(&from, b"x").unwrap();
        (dir, LinkCapabilities::new(), from, to)
    }

    #[test]
    fn reflink_is_attempted_until_something_fails() {
        let (_dir, caps, from, to) = fixture();
        assert!(caps.reflink_likely(&from, &to));
    }

    #[test]
    fn a_recorded_failure_blocks_the_whole_filesystem_pair() {
        let (dir, caps, from, to) = fixture();
        caps.record_reflink_outcome(&from, &to, false);

        assert!(!caps.reflink_likely(&from, &to));
        // Keyed by (device, device), so another path on the same filesystem is
        // blocked too. That is the point of the memo.
        assert!(!caps.reflink_likely(&from, &dir.path().join("other.txt")));
    }

    #[test]
    fn a_later_success_clears_a_recorded_failure() {
        let (_dir, caps, from, to) = fixture();
        caps.record_reflink_outcome(&from, &to, false);
        caps.record_reflink_outcome(&from, &to, true);

        assert!(caps.reflink_likely(&from, &to));
    }

    #[test]
    fn hardlink_state_is_independent_of_reflink_state() {
        let (_dir, caps, from, to) = fixture();
        caps.record_reflink_outcome(&from, &to, false);

        assert!(!caps.reflink_likely(&from, &to));
        assert!(caps.hardlink_likely(&from, &to));
    }

    #[test]
    fn a_success_before_any_failure_writes_nothing() {
        // The fast path must stay allocation- and lock-free while no failure
        // has been seen; recording a success then must not populate the cache.
        let (_dir, caps, from, to) = fixture();
        caps.record_reflink_outcome(&from, &to, true);

        assert!(
            caps.cache.get().is_none(),
            "cache was initialized on success"
        );
    }
}
