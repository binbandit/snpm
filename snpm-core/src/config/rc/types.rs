use crate::config::{AuthScheme, HoistingMode};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct RegistryConfig {
    pub default_registry: String,
    pub scoped: BTreeMap<String, String>,
    pub registry_auth: BTreeMap<String, String>,
    /// Halves of npm's `username` + `_password` pair, held until every RC file
    /// has been read: the two can be declared in different files, and combining
    /// them early would drop whichever arrived second.
    pub registry_username: BTreeMap<String, String>,
    pub registry_password: BTreeMap<String, String>,
    pub registry_auth_schemes: BTreeMap<String, AuthScheme>,
    pub default_auth_token: Option<String>,
    /// Host of the registry the bare `default_auth_token` was declared against.
    /// Used to drop the token when a later RC file repoints the default
    /// registry somewhere else; never read outside RC parsing.
    pub default_auth_token_host: Option<String>,
    pub hoisting: Option<HoistingMode>,
    pub disable_global_virtual_store_for_packages: Option<BTreeSet<String>>,
    pub default_auth_basic: bool,
    pub always_auth: bool,
    pub save_exact: Option<bool>,
    pub save_prefix: Option<String>,
}
