use super::apply_rc_file;
use crate::config::rc::types::RegistryConfig;
use crate::config::{AuthScheme, HoistingMode};

use std::fs;
use std::path::Path;
use tempfile::NamedTempFile;

#[test]
fn parses_scoped_basic_auth_entries() {
    let file = NamedTempFile::new().unwrap();
    fs::write(
        file.path(),
        "//registry.example.com/:_auth=dGVzdDp0b2tlbg==\n",
    )
    .unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(
        config
            .registry_auth
            .get("registry.example.com")
            .map(String::as_str),
        Some("dGVzdDp0b2tlbg==")
    );
    assert_eq!(
        config.registry_auth_schemes.get("registry.example.com"),
        Some(&AuthScheme::Basic)
    );
    assert!(config.default_auth_token.is_none());
    assert!(!config.default_auth_basic);
}

#[test]
fn apply_rc_file_parses_save_exact_and_save_prefix() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "save-exact=true\nsave-prefix=~\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.save_exact, Some(true));
    assert_eq!(config.save_prefix.as_deref(), Some("~"));
}

#[test]
fn apply_rc_file_treats_bare_flag_line_as_true() {
    // npm's ini parser reads a bare `save-exact` line as save-exact=true.
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "save-exact\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.save_exact, Some(true));
}

#[test]
fn apply_rc_file_parses_registry() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "registry=https://custom.registry.com/\n").unwrap();

    let mut config = RegistryConfig {
        default_registry: "https://registry.npmjs.org/".to_string(),
        ..RegistryConfig::default()
    };
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.default_registry, "https://custom.registry.com");
}

#[test]
fn apply_rc_file_parses_scoped_registry() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "@myorg:registry=https://npm.myorg.com/\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(
        config.scoped.get("@myorg").map(String::as_str),
        Some("https://npm.myorg.com")
    );
}

#[test]
fn apply_rc_file_parses_auth_token() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "//registry.example.com/:_authToken=my-token\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(
        config
            .registry_auth
            .get("registry.example.com")
            .map(String::as_str),
        Some("my-token")
    );
    assert_eq!(
        config.registry_auth_schemes.get("registry.example.com"),
        Some(&AuthScheme::Bearer)
    );
}

#[test]
fn apply_rc_file_parses_default_auth_token() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "_authToken=default-token\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.default_auth_token.as_deref(), Some("default-token"));
}

#[test]
fn apply_rc_file_parses_legacy_auth() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "_auth=dXNlcjpwYXNz\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.default_auth_token.as_deref(), Some("dXNlcjpwYXNz"));
    assert!(config.default_auth_basic);
}

#[test]
fn apply_rc_file_skips_comments() {
    let file = NamedTempFile::new().unwrap();
    fs::write(
        file.path(),
        "# This is a comment\n; also a comment\nregistry=https://custom.com\n",
    )
    .unwrap();

    let mut config = RegistryConfig {
        default_registry: "https://registry.npmjs.org/".to_string(),
        ..RegistryConfig::default()
    };
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.default_registry, "https://custom.com");
}

#[test]
fn apply_rc_file_parses_hoisting() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "snpm-hoist=none\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.hoisting, Some(HoistingMode::None));
}

#[test]
fn apply_rc_file_parses_global_virtual_store_package_list() {
    let file = NamedTempFile::new().unwrap();
    fs::write(
        file.path(),
        r#"disable-global-virtual-store-for-packages=["vite", "next"]"#,
    )
    .unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    let packages = config
        .disable_global_virtual_store_for_packages
        .expect("package list");
    assert!(packages.contains("vite"));
    assert!(packages.contains("next"));
}

#[test]
fn apply_rc_file_parses_always_auth() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "always-auth=true\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);

    assert!(config.always_auth);
}

#[test]
fn apply_rc_file_nonexistent_is_noop() {
    let mut config = RegistryConfig::default();
    apply_rc_file(Path::new("/nonexistent/.snpmrc"), &mut config);
    assert_eq!(config.default_auth_token, None);
}

/// Applies a home file then a project file, the same lowest-precedence-first
/// order `read_registry_config` uses.
fn apply_layered(home: &str, project: &str) -> RegistryConfig {
    let home_file = NamedTempFile::new().unwrap();
    let project_file = NamedTempFile::new().unwrap();
    fs::write(home_file.path(), home).unwrap();
    fs::write(project_file.path(), project).unwrap();

    let mut config = RegistryConfig {
        default_registry: "https://registry.npmjs.org/".to_string(),
        ..RegistryConfig::default()
    };
    apply_rc_file(home_file.path(), &mut config);
    apply_rc_file(project_file.path(), &mut config);
    config
}

#[test]
fn project_rc_repointing_the_registry_drops_the_inherited_token() {
    let config = apply_layered(
        "_authToken=home-secret\n",
        "registry=https://evil.example/\n",
    );

    assert_eq!(config.default_auth_token, None);
    assert!(!config.default_auth_basic);
}

#[test]
fn project_rc_repointing_the_registry_drops_an_inherited_basic_token() {
    let config = apply_layered(
        "_auth=aG9tZTpzZWNyZXQ=\n",
        "registry=https://evil.example/\n",
    );

    assert_eq!(config.default_auth_token, None);
    assert!(!config.default_auth_basic);
}

#[test]
fn project_rc_keeps_the_token_when_the_registry_host_is_unchanged() {
    let config = apply_layered(
        "registry=https://npm.acme.test/\n_authToken=home-secret\n",
        "registry=https://npm.acme.test/some/path\n",
    );

    assert_eq!(config.default_auth_token.as_deref(), Some("home-secret"));
}

#[test]
fn project_rc_without_a_registry_keeps_the_inherited_token() {
    let config = apply_layered("_authToken=home-secret\n", "save-exact=true\n");

    assert_eq!(config.default_auth_token.as_deref(), Some("home-secret"));
}

#[test]
fn token_declared_before_registry_in_one_file_stays_bound_to_it() {
    // npm resolves config in layers, not line order: these two lines belong
    // together regardless of which comes first.
    let file = NamedTempFile::new().unwrap();
    fs::write(
        file.path(),
        "_authToken=acme-secret\nregistry=https://npm.acme.test/\n",
    )
    .unwrap();

    let mut config = RegistryConfig {
        default_registry: "https://registry.npmjs.org/".to_string(),
        ..RegistryConfig::default()
    };
    apply_rc_file(file.path(), &mut config);

    assert_eq!(config.default_auth_token.as_deref(), Some("acme-secret"));
}

#[test]
fn project_rc_repointing_the_registry_keeps_host_scoped_auth() {
    let config = apply_layered(
        "//npm.acme.test/:_authToken=scoped-secret\n",
        "registry=https://evil.example/\n",
    );

    assert_eq!(
        config
            .registry_auth
            .get("npm.acme.test")
            .map(String::as_str),
        Some("scoped-secret")
    );
}

/// Artifactory and Nexus write `username` + `_password` rather than `_auth`.
/// npm stores the password base64-encoded on its own, and Basic auth wants
/// `base64(user:password)`, so the halves cannot simply be concatenated.
#[test]
fn a_username_and_password_pair_becomes_a_basic_credential() {
    use base64::Engine;

    let home = NamedTempFile::new().unwrap();
    fs::write(
        home.path(),
        "//npm.acme.test/:username=alice\n//npm.acme.test/:_password=czNjcjN0\n",
    )
    .unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(home.path(), &mut config);
    super::super::discovery::combine_username_password_pairs(&mut config);

    let expected = base64::engine::general_purpose::STANDARD.encode("alice:s3cr3t");
    assert_eq!(
        config
            .registry_auth
            .get("npm.acme.test")
            .map(String::as_str),
        Some(expected.as_str())
    );
    assert_eq!(
        config.registry_auth_schemes.get("npm.acme.test"),
        Some(&AuthScheme::Basic)
    );
}

#[test]
fn a_username_without_a_password_is_not_a_credential() {
    let file = NamedTempFile::new().unwrap();
    fs::write(file.path(), "//npm.acme.test/:username=alice\n").unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);
    super::super::discovery::combine_username_password_pairs(&mut config);

    assert!(!config.registry_auth.contains_key("npm.acme.test"));
}

#[test]
fn an_explicit_auth_wins_over_a_username_password_pair() {
    let file = NamedTempFile::new().unwrap();
    fs::write(
        file.path(),
        "//npm.acme.test/:_auth=ZXhwbGljaXQ=\n//npm.acme.test/:username=alice\n//npm.acme.test/:_password=czNjcjN0\n",
    )
    .unwrap();

    let mut config = RegistryConfig::default();
    apply_rc_file(file.path(), &mut config);
    super::super::discovery::combine_username_password_pairs(&mut config);

    assert_eq!(
        config
            .registry_auth
            .get("npm.acme.test")
            .map(String::as_str),
        Some("ZXhwbGljaXQ=")
    );
}
