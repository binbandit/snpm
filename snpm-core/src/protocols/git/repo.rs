use super::spec::GitSpec;
use crate::{Result, SnpmConfig, SnpmError};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::process::Command;

/// Longest readable prefix kept in a git cache directory name before the hash
/// takes over. Repository URLs have no length limit; directory names do.
const MAX_REPO_DIR_PREFIX: usize = 64;

/// Distinguishes concurrent clones inside one process; the pid alone would let
/// two threads pick the same staging directory.
static NEXT_CLONE_ID: AtomicU64 = AtomicU64::new(0);

/// Cache directory for a git repository.
///
/// A git URL can carry credentials (`https://user:token@host/repo`), and this
/// directory name is not private: `git/manifest.rs` publishes it as the
/// package's `tarball`, which is then written into `snpm-lock.yaml` and
/// committed. Strip the userinfo before it reaches the name, and hash the
/// stripped URL so two repositories that sanitize to the same text still get
/// their own cache.
pub(super) fn repo_cache_dir(config: &SnpmConfig, url: &str) -> PathBuf {
    let redacted = strip_userinfo(url);

    let mut hasher = Sha256::new();
    hasher.update(redacted.as_bytes());
    let digest = hex::encode(hasher.finalize());

    let prefix: String = redacted
        .replace(|c: char| !c.is_alphanumeric(), "_")
        .chars()
        .take(MAX_REPO_DIR_PREFIX)
        .collect();

    config
        .cache_dir
        .join("git")
        .join(format!("{prefix}-{}", &digest[..16]))
}

/// Removes any `user@` or `user:password@` prefix from a URL's authority.
///
/// Covers both `scheme://user:token@host/path` and scp-style `user:token@host:path`,
/// which a dependency spec may use either of. The result only ever becomes a
/// directory name, so dropping a harmless username along with a secret one
/// costs nothing and keeps the rule simple.
fn strip_userinfo(url: &str) -> String {
    let (scheme, rest) = match url.split_once("://") {
        Some((scheme, rest)) => (&url[..scheme.len() + "://".len()], rest),
        None => ("", url),
    };

    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (authority, tail) = rest.split_at(authority_end);

    match authority.rsplit_once('@') {
        Some((_, host)) => format!("{scheme}{host}{tail}"),
        None => url.to_string(),
    }
}

pub(super) async fn prepare_repo(cache_dir: &Path, spec: &GitSpec, raw: &str) -> Result<PathBuf> {
    // Repo and committish come from dependency specs (possibly a
    // transitive dependency's lockfile). A value starting with `-`
    // would be parsed by git as an option — `--upload-pack=<cmd>`
    // executes arbitrary commands during resolve, before any lifecycle
    // script policy applies. Refuse them outright.
    reject_option_like(&spec.repo, raw)?;
    if let Some(committish) = spec.committish.as_deref() {
        reject_option_like(committish, raw)?;
    }

    ensure_cache_dir(cache_dir)?;

    let repo_dir = cache_dir.join("repo");
    if repo_dir.exists() {
        fetch_repo(&repo_dir, spec.committish.as_deref(), raw).await?;
    } else {
        clone_repo(
            cache_dir,
            &repo_dir,
            &spec.repo,
            spec.committish.as_deref(),
            raw,
        )
        .await?;
    }

    checkout_repo(&repo_dir, spec.committish.as_deref(), raw).await?;
    Ok(repo_dir)
}

fn reject_option_like(value: &str, raw: &str) -> Result<()> {
    if value.starts_with('-') {
        return Err(SnpmError::ResolutionFailed {
            name: raw.to_string(),
            range: value.to_string(),
            reason: "git repository/committish must not start with '-'".to_string(),
        });
    }
    Ok(())
}

fn ensure_cache_dir(cache_dir: &Path) -> Result<()> {
    if cache_dir.exists() {
        return Ok(());
    }

    fs::create_dir_all(cache_dir).map_err(|source| SnpmError::Io {
        path: cache_dir.to_path_buf(),
        source,
    })
}

async fn fetch_repo(repo_dir: &Path, committish: Option<&str>, raw: &str) -> Result<()> {
    if let Some(revision) = committish
        && run_git_command(
            repo_dir,
            raw,
            revision,
            ["fetch", "--depth", "1", "origin", revision],
            "fetch",
        )
        .await
        .is_ok()
    {
        return Ok(());
    }

    run_git_command(
        repo_dir,
        raw,
        "latest",
        ["fetch", "--all", "--tags", "--prune"],
        "fetch",
    )
    .await
}

/// A staging directory name unique to this clone attempt.
fn staging_clone_name() -> String {
    format!(
        ".repo.{}.{}",
        std::process::id(),
        NEXT_CLONE_ID.fetch_add(1, Ordering::Relaxed)
    )
}

/// Clone into a staging directory and rename it into place.
///
/// Cloning straight to `repo` makes concurrent installs of the same spec race:
/// each sees the directory missing, each runs `git clone`, one wins and the
/// rest fail with "destination path 'repo' already exists". The committish is
/// part of the cache key, so whoever wins produced the revision everyone
/// wanted, and the losers can simply use it.
async fn clone_repo(
    cache_dir: &Path,
    repo_dir: &Path,
    repo: &str,
    committish: Option<&str>,
    raw: &str,
) -> Result<()> {
    let staging_name = staging_clone_name();
    let staging = cache_dir.join(&staging_name);
    if staging.exists() {
        fs::remove_dir_all(&staging).ok();
    }

    let cloned = clone_into(cache_dir, &staging_name, repo, committish, raw).await;
    if let Err(error) = cloned {
        fs::remove_dir_all(&staging).ok();
        return Err(error);
    }

    match fs::rename(&staging, repo_dir) {
        Ok(()) => Ok(()),
        // Another install finished the same clone first. Its result is the same
        // revision, so drop ours rather than failing.
        Err(_) if repo_dir.is_dir() => {
            fs::remove_dir_all(&staging).ok();
            Ok(())
        }
        Err(source) => {
            fs::remove_dir_all(&staging).ok();
            Err(SnpmError::WriteFile {
                path: repo_dir.to_path_buf(),
                source,
            })
        }
    }
}

async fn clone_into(
    cache_dir: &Path,
    destination: &str,
    repo: &str,
    committish: Option<&str>,
    raw: &str,
) -> Result<()> {
    if let Some(revision) = committish
        && run_git_command(
            cache_dir,
            raw,
            revision,
            [
                "clone",
                "--depth",
                "1",
                "--branch",
                revision,
                "--",
                repo,
                destination,
            ],
            "clone",
        )
        .await
        .is_ok()
    {
        return Ok(());
    }

    run_git_command(
        cache_dir,
        raw,
        "latest",
        ["clone", "--", repo, destination],
        "clone",
    )
    .await
}

async fn checkout_repo(repo_dir: &Path, committish: Option<&str>, raw: &str) -> Result<()> {
    let target = if let Some(revision) = committish {
        revision.to_string()
    } else {
        default_remote_head(repo_dir)
            .await
            .unwrap_or_else(|| "HEAD".to_string())
    };

    run_git_command(
        repo_dir,
        raw,
        &target,
        ["checkout", "--force", target.as_str()],
        "checkout",
    )
    .await
}

/// Git-level flags that disable the `ext::` and `fd::` remote-helper
/// transports, which can execute arbitrary commands during a
/// clone/fetch. Even though the spec router should never route such a URL
/// to the git resolver, this is defense-in-depth: legitimate transports
/// (https/ssh/git/file) are unaffected.
const GIT_TRANSPORT_HARDENING: [&str; 4] = [
    "-c",
    "protocol.ext.allow=never",
    "-c",
    "protocol.fd.allow=never",
];

/// Git will block on a terminal prompt for credentials, and an install running
/// in CI or behind a progress bar has no one to answer it - the process just
/// hangs. Fail the fetch instead, so a missing credential reports as an error.
/// `GIT_ASKPASS`/`SSH_ASKPASS` are emptied too, or git delegates to a GUI
/// prompt rather than failing.
fn harden_git_command(command: &mut Command) -> &mut Command {
    command
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("SSH_ASKPASS", "")
        .env("GCM_INTERACTIVE", "never")
}

async fn run_git_command<const N: usize>(
    dir: &Path,
    raw: &str,
    range: &str,
    args: [&str; N],
    action: &str,
) -> Result<()> {
    let mut command = Command::new("git");
    harden_git_command(&mut command);
    let output = command
        .current_dir(dir)
        .args(GIT_TRANSPORT_HARDENING)
        .args(args)
        .output()
        .await
        .map_err(|error| SnpmError::ResolutionFailed {
            name: raw.to_string(),
            range: range.to_string(),
            reason: format!("Failed to run git {action}: {error}"),
        })?;

    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr);
    Err(SnpmError::ResolutionFailed {
        name: raw.to_string(),
        range: range.to_string(),
        reason: format!("git {action} failed: {}", stderr.trim()),
    })
}

async fn default_remote_head(repo_dir: &Path) -> Option<String> {
    let mut command = Command::new("git");
    harden_git_command(&mut command);
    let output = command
        .current_dir(repo_dir)
        .arg("symbolic-ref")
        .arg("--quiet")
        .arg("--short")
        .arg("refs/remotes/origin/HEAD")
        .output()
        .await
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let head = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if head.is_empty() { None } else { Some(head) }
}

#[cfg(test)]
mod tests {
    use super::{Command, harden_git_command, repo_cache_dir, staging_clone_name, strip_userinfo};
    use crate::SnpmConfig;

    #[test]
    fn concurrent_clones_do_not_share_a_staging_directory() {
        // Two installs of the same spec would otherwise clone into the same
        // path, and all but one would fail with "destination already exists".
        let first = staging_clone_name();
        let second = staging_clone_name();

        assert_ne!(first, second);
        assert!(first.starts_with(".repo."), "{first}");
    }

    #[test]
    fn harden_git_command_disables_every_interactive_prompt() {
        let mut command = Command::new("git");
        harden_git_command(&mut command);

        let env: std::collections::BTreeMap<String, String> = command
            .as_std()
            .get_envs()
            .filter_map(|(key, value)| {
                Some((
                    key.to_string_lossy().into_owned(),
                    value?.to_string_lossy().into_owned(),
                ))
            })
            .collect();

        assert_eq!(
            env.get("GIT_TERMINAL_PROMPT").map(String::as_str),
            Some("0")
        );
        assert_eq!(env.get("GIT_ASKPASS").map(String::as_str), Some(""));
        assert_eq!(env.get("SSH_ASKPASS").map(String::as_str), Some(""));
        assert_eq!(
            env.get("GCM_INTERACTIVE").map(String::as_str),
            Some("never")
        );
    }

    #[test]
    fn strip_userinfo_removes_user_and_password() {
        assert_eq!(
            strip_userinfo("https://alice:s3cr3t@github.com/acme/repo.git"),
            "https://github.com/acme/repo.git"
        );
    }

    #[test]
    fn strip_userinfo_removes_a_bare_token() {
        assert_eq!(
            strip_userinfo("https://ghp_deadbeef@github.com/acme/repo.git"),
            "https://github.com/acme/repo.git"
        );
    }

    #[test]
    fn strip_userinfo_leaves_a_clean_url_alone() {
        assert_eq!(
            strip_userinfo("https://github.com/acme/repo.git"),
            "https://github.com/acme/repo.git"
        );
    }

    #[test]
    fn strip_userinfo_ignores_an_at_sign_outside_the_authority() {
        assert_eq!(
            strip_userinfo("https://github.com/acme/repo.git?ref=a@b"),
            "https://github.com/acme/repo.git?ref=a@b"
        );
    }

    #[test]
    fn strip_userinfo_removes_a_password_from_an_scp_style_remote() {
        assert_eq!(
            strip_userinfo("alice:s3cr3t@github.com:acme/repo.git"),
            "github.com:acme/repo.git"
        );
    }

    #[test]
    fn strip_userinfo_drops_the_username_from_an_scp_style_remote() {
        // The name only has to be stable and secret-free, not a usable remote.
        assert_eq!(
            strip_userinfo("git@github.com:acme/repo.git"),
            "github.com:acme/repo.git"
        );
    }

    #[test]
    fn strip_userinfo_keeps_a_committish_suffix() {
        // The committish is part of the cache identity; each one gets its own
        // clone directory.
        assert_eq!(
            strip_userinfo("https://tok@github.com/acme/repo.git#v1.2.3"),
            "https://github.com/acme/repo.git#v1.2.3"
        );
    }

    #[test]
    fn repo_cache_dir_keeps_credentials_out_of_the_path() {
        let config = SnpmConfig::for_tests();
        let dir = repo_cache_dir(&config, "https://alice:s3cr3t@github.com/acme/repo.git");
        let rendered = dir.display().to_string();

        assert!(!rendered.contains("s3cr3t"), "{rendered}");
        assert!(!rendered.contains("alice"), "{rendered}");
        assert!(rendered.contains("github_com"), "{rendered}");
    }

    #[test]
    fn repo_cache_dir_is_stable_across_credential_changes() {
        // The cache identifies a repository, not whoever authenticated to it.
        let config = SnpmConfig::for_tests();

        assert_eq!(
            repo_cache_dir(&config, "https://alice:one@github.com/acme/repo.git"),
            repo_cache_dir(&config, "https://bob:two@github.com/acme/repo.git")
        );
    }

    #[test]
    fn repo_cache_dir_separates_repositories_that_sanitize_alike() {
        let config = SnpmConfig::for_tests();

        assert_ne!(
            repo_cache_dir(&config, "https://github.com/acme/repo.git"),
            repo_cache_dir(&config, "https://github.com/acme-repo.git")
        );
    }
}
