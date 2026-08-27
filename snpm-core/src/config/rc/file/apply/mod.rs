mod auth;
mod entries;

use super::super::types::RegistryConfig;
use super::super::url::host_from_url;
use super::parse::parse_rc_entry;
use std::fs;
use std::path::Path;

use entries::apply_rc_entry;

pub fn apply_rc_file(path: &Path, config: &mut RegistryConfig) {
    if !path.is_file() {
        return;
    }

    let Ok(data) = fs::read_to_string(path) else {
        return;
    };

    let mut declared_registry = false;
    let mut declared_default_token = false;

    for line in data.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }

        let Some((key, value)) = parse_rc_entry(trimmed) else {
            continue;
        };

        if !value.is_empty() {
            match key {
                "registry" => declared_registry = true,
                "_authToken" | "_auth" => declared_default_token = true,
                _ => {}
            }
        }

        apply_rc_entry(config, key, value);
    }

    rebind_default_auth_token(config, declared_registry, declared_default_token);
}

/// A bare `_authToken` belongs to the registry configured alongside it. RC files
/// are applied lowest-precedence first, so a project `.npmrc` is read after the
/// user's home one and can repoint `registry` at an arbitrary host. Without this,
/// a token from `~/.npmrc` would be sent to whatever host that project named.
///
/// Reconciling once per file rather than per line keeps `_authToken` and
/// `registry` order-independent within a single file, matching npm's
/// config-layer semantics. Host-scoped `//host/:_authToken` entries are already
/// bound to their host and are untouched.
fn rebind_default_auth_token(
    config: &mut RegistryConfig,
    declared_registry: bool,
    declared_default_token: bool,
) {
    let registry_host = host_from_url(&config.default_registry);

    if declared_default_token {
        config.default_auth_token_host = registry_host;
        return;
    }

    if declared_registry
        && config.default_auth_token.is_some()
        && config.default_auth_token_host != registry_host
    {
        config.default_auth_token = None;
        config.default_auth_basic = false;
        config.default_auth_token_host = None;
    }
}

#[cfg(test)]
mod tests;
