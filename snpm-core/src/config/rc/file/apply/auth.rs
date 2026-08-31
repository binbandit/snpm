use super::super::super::types::RegistryConfig;
use crate::config::AuthScheme;

pub(super) fn apply_scoped_auth(config: &mut RegistryConfig, rest: &str, value: &str) {
    let Some((host_and_path, credential)) = parse_scoped_auth_key(rest) else {
        return;
    };

    if value.is_empty() {
        return;
    }

    let host = normalize_auth_host(host_and_path);
    if host.is_empty() {
        return;
    }

    match credential {
        Credential::Token(scheme) => {
            config.registry_auth.insert(host.clone(), value.to_string());
            config.registry_auth_schemes.insert(host, scheme);
        }
        // Held until every file has been read; see `RegistryConfig`.
        Credential::Username => {
            config.registry_username.insert(host, value.to_string());
        }
        Credential::Password => {
            config.registry_password.insert(host, value.to_string());
        }
    }
}

/// Which half of a registry's credentials an RC key carries.
enum Credential {
    Token(AuthScheme),
    Username,
    Password,
}

fn parse_scoped_auth_key(rest: &str) -> Option<(&str, Credential)> {
    // Longest suffixes first: `:_authToken` also ends with `:_auth` would be a
    // mis-parse, and `/:` and `:` forms both appear in the wild.
    const KEYS: [(&str, &str); 4] = [
        ("_authToken", "token-bearer"),
        ("_password", "password"),
        ("username", "username"),
        ("_auth", "token-basic"),
    ];

    for (key, kind) in KEYS {
        for separator in ["/:", ":"] {
            if let Some(prefix) = rest.strip_suffix(&format!("{separator}{key}")) {
                let credential = match kind {
                    "token-bearer" => Credential::Token(AuthScheme::Bearer),
                    "token-basic" => Credential::Token(AuthScheme::Basic),
                    "username" => Credential::Username,
                    _ => Credential::Password,
                };
                return Some((prefix, credential));
            }
        }
    }

    None
}

fn normalize_auth_host(host_and_path: &str) -> String {
    let raw_host = host_and_path
        .split('/')
        .next()
        .unwrap_or("")
        .trim()
        .trim_end_matches('/');

    let host = raw_host.to_ascii_lowercase();
    let Some((name, port)) = host.split_once(':') else {
        return host;
    };

    if port == "80" || port == "443" {
        name.to_string()
    } else {
        host
    }
}
