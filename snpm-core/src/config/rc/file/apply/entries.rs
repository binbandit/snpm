use super::super::super::types::RegistryConfig;
use super::super::super::url::normalize_registry_url;
use super::auth::apply_scoped_auth;
use crate::config::{HoistingMode, parse_package_name_list};

/// What an entry changed, as far as binding the bare auth token is concerned.
#[derive(PartialEq, Eq)]
pub(super) enum RcEntryEffect {
    SetRegistry,
    SetDefaultToken,
    Other,
}

pub(super) fn apply_rc_entry(
    config: &mut RegistryConfig,
    key: &str,
    value: String,
) -> RcEntryEffect {
    if key == "registry" {
        if value.is_empty() {
            return RcEntryEffect::Other;
        }
        config.default_registry = normalize_registry_url(&value);
        return RcEntryEffect::SetRegistry;
    }

    if matches!(key, "snpm-hoist" | "snpm.hoist" | "snpm_hoist") {
        if let Some(mode) = HoistingMode::parse(&value) {
            config.hoisting = Some(mode);
        }
        return RcEntryEffect::Other;
    }

    if matches!(
        key,
        "disableGlobalVirtualStoreForPackages"
            | "disable-global-virtual-store-for-packages"
            | "disable_global_virtual_store_for_packages"
    ) {
        config.disable_global_virtual_store_for_packages = Some(parse_package_name_list(&value));
        return RcEntryEffect::Other;
    }

    if let Some(scope) = key.strip_suffix(":registry") {
        let scope = scope.trim();
        if !scope.is_empty() && !value.is_empty() {
            config
                .scoped
                .insert(scope.to_string(), normalize_registry_url(&value));
        }
        return RcEntryEffect::Other;
    }

    if let Some(rest) = key.strip_prefix("//") {
        apply_scoped_auth(config, rest, &value);
        return RcEntryEffect::Other;
    }

    match key {
        "_authToken" if !value.is_empty() => {
            config.default_auth_token = Some(value);
            return RcEntryEffect::SetDefaultToken;
        }
        "_auth" if !value.is_empty() => {
            config.default_auth_token = Some(value);
            config.default_auth_basic = true;
            return RcEntryEffect::SetDefaultToken;
        }
        "always-auth" | "always_auth" | "always.auth" => {
            config.always_auth = is_enabled(&value);
        }
        "save-exact" | "save_exact" => {
            config.save_exact = Some(is_enabled(&value));
        }
        "save-prefix" | "save_prefix" => {
            // An empty save-prefix is meaningful: it pins exact versions,
            // exactly like npm. Preserve it verbatim.
            config.save_prefix = Some(value.trim().to_string());
        }
        _ => {}
    }

    RcEntryEffect::Other
}

fn is_enabled(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "y" | "on"
    )
}
