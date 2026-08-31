use crate::operations::install::utils::ParsedSpec;
use crate::registry::RegistryProtocol;
use std::collections::BTreeMap;

pub fn parse_requested_with_protocol(
    specs: &[String],
) -> (BTreeMap<String, String>, BTreeMap<String, RegistryProtocol>) {
    let mut ranges = BTreeMap::new();
    let mut protocols = BTreeMap::new();

    for spec in specs {
        let parsed = parse_requested_spec(spec);
        ranges.insert(parsed.name.clone(), parsed.range.clone());

        if let Some(protocol_str) = parsed.protocol.as_deref() {
            let protocol = match protocol_str {
                "npm" => RegistryProtocol::npm(),
                "git" => RegistryProtocol::git(),
                "jsr" => RegistryProtocol::jsr(),
                other if other.starts_with("git+") => RegistryProtocol::git(),
                other => RegistryProtocol::custom(other),
            };
            protocols.insert(parsed.name.clone(), protocol);
        }
    }

    (ranges, protocols)
}

pub fn parse_requested_spec(spec: &str) -> ParsedSpec {
    // Tested before anything splits on `:`. A git spec is a whole location, not
    // a `protocol:name` pair: splitting `github:owner/repo` leaves `owner/repo`
    // as a package name and sends it to the registry, which 404s.
    //
    // Classified by `detect_manifest_protocol` rather than by `is_git_spec`
    // directly, because the git shorthand matcher also accepts `owner/name`
    // shapes like `npm:@scope/pkg` - that function checks the explicit
    // protocols first, and reusing it keeps one classifier for one grammar.
    if super::protocol::detect_manifest_protocol(spec)
        .is_some_and(|protocol| protocol.name == "git")
    {
        return ParsedSpec {
            name: git_package_name(spec),
            range: spec.to_string(),
            protocol: Some("git".to_string()),
        };
    }

    // `alias@npm:real@range` (and jsr aliases) keep the alias as the
    // dependency name and the whole `npm:...` tail as its range — the
    // same shape a manifest alias entry uses. Without this, the text
    // before the colon ("alias@npm") was mistaken for a protocol and
    // the alias name was lost.
    if let Some((name, range)) = split_alias_spec(spec) {
        return ParsedSpec {
            name,
            range,
            protocol: None,
        };
    }

    let (protocol, rest) = split_protocol_prefix(spec);
    let (name, range) = split_package_spec(rest);

    ParsedSpec {
        name,
        range,
        protocol,
    }
}

/// A provisional dependency name for a git spec, taken from the repository
/// path.
///
/// The authoritative name is the one in the cloned package's manifest, and the
/// manifest is written after resolution, so this only has to be good enough to
/// resolve with. The repository's last path segment is what it almost always
/// turns out to be.
fn git_package_name(spec: &str) -> String {
    let without_committish = spec.split('#').next().unwrap_or(spec);
    let without_query = without_committish
        .split('?')
        .next()
        .unwrap_or(without_committish);

    without_query
        .trim_end_matches('/')
        .rsplit(['/', ':'])
        .find(|segment| !segment.is_empty())
        .unwrap_or(without_query)
        .trim_end_matches(".git")
        .to_string()
}

fn split_alias_spec(spec: &str) -> Option<(String, String)> {
    for marker in ["@npm:", "@jsr:"] {
        if let Some(index) = spec.find(marker)
            && index > 0
        {
            return Some((spec[..index].to_string(), spec[index + 1..].to_string()));
        }
    }
    None
}

pub fn parse_spec(spec: &str) -> (String, String) {
    split_package_spec(spec)
}

fn split_protocol_prefix(spec: &str) -> (Option<String>, &str) {
    let Some(index) = spec.find(':') else {
        return (None, spec);
    };

    let (prefix, after) = spec.split_at(index);
    if prefix.is_empty() {
        (None, spec)
    } else {
        (Some(prefix.to_string()), &after[1..])
    }
}

fn split_package_spec(spec: &str) -> (String, String) {
    if let Some(without_at) = spec.strip_prefix('@') {
        if let Some(index) = without_at.rfind('@') {
            let (scope_and_name, range) = without_at.split_at(index);
            return (
                format!("@{}", scope_and_name),
                range.trim_start_matches('@').to_string(),
            );
        }

        return (spec.to_string(), "latest".to_string());
    }

    if let Some(index) = spec.rfind('@') {
        let (name, range) = spec.split_at(index);
        (name.to_string(), range.trim_start_matches('@').to_string())
    } else {
        (spec.to_string(), "latest".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_spec_simple() {
        let (name, range) = parse_spec("lodash@^4.0.0");
        assert_eq!(name, "lodash");
        assert_eq!(range, "^4.0.0");
    }

    #[test]
    fn parse_spec_scoped() {
        let (name, range) = parse_spec("@types/node@^18.0.0");
        assert_eq!(name, "@types/node");
        assert_eq!(range, "^18.0.0");
    }

    #[test]
    fn parse_spec_no_version() {
        let (name, range) = parse_spec("lodash");
        assert_eq!(name, "lodash");
        assert_eq!(range, "latest");
    }

    #[test]
    fn parse_spec_scoped_no_version() {
        let (name, range) = parse_spec("@types/node");
        assert_eq!(name, "@types/node");
        assert_eq!(range, "latest");
    }

    #[test]
    fn parse_requested_spec_with_protocol() {
        let parsed = parse_requested_spec("npm:@scope/pkg@^1.0.0");
        assert_eq!(parsed.protocol.as_deref(), Some("npm"));
        assert_eq!(parsed.name, "@scope/pkg");
        assert_eq!(parsed.range, "^1.0.0");
    }

    #[test]
    fn parse_requested_spec_no_protocol() {
        let parsed = parse_requested_spec("lodash@^4.0.0");
        assert_eq!(parsed.name, "lodash");
        assert_eq!(parsed.range, "^4.0.0");
    }

    #[test]
    fn parse_requested_spec_alias() {
        let parsed = parse_requested_spec("my-alias@npm:lodash@^4.0.0");
        assert_eq!(parsed.protocol, None);
        assert_eq!(parsed.name, "my-alias");
        assert_eq!(parsed.range, "npm:lodash@^4.0.0");
    }

    #[test]
    fn parse_requested_spec_scoped_alias() {
        let parsed = parse_requested_spec("@myorg/tool@npm:@scope/pkg@^1.0.0");
        assert_eq!(parsed.protocol, None);
        assert_eq!(parsed.name, "@myorg/tool");
        assert_eq!(parsed.range, "npm:@scope/pkg@^1.0.0");
    }

    #[test]
    fn parse_requested_spec_bare_protocol_still_works() {
        let parsed = parse_requested_spec("npm:@scope/pkg@^1.0.0");
        assert_eq!(parsed.protocol.as_deref(), Some("npm"));
        assert_eq!(parsed.name, "@scope/pkg");
        assert_eq!(parsed.range, "^1.0.0");
    }
}

#[cfg(test)]
mod git_spec_tests {
    use super::parse_requested_spec;

    /// Every one of these used to be split on the first `:`, which left the
    /// repository path as a package name and sent it to the registry.
    #[test]
    fn git_specs_keep_the_whole_location_as_the_range() {
        for (spec, expected_name) in [
            ("github:jonschlinkert/is-odd", "is-odd"),
            ("github:acme/pkg#v1.2.3", "pkg"),
            ("gitlab:acme/pkg", "pkg"),
            ("bitbucket:acme/pkg", "pkg"),
            ("git+https://github.com/acme/pkg.git", "pkg"),
            ("git+https://github.com/acme/pkg.git#v1", "pkg"),
            ("git+ssh://git@github.com/acme/pkg.git#v1", "pkg"),
            ("git://github.com/acme/pkg.git", "pkg"),
        ] {
            let parsed = parse_requested_spec(spec);
            assert_eq!(parsed.name, expected_name, "name for {spec}");
            assert_eq!(parsed.range, spec, "range for {spec}");
            assert_eq!(
                parsed.protocol.as_deref(),
                Some("git"),
                "protocol for {spec}"
            );
        }
    }

    #[test]
    fn a_registry_spec_is_unaffected() {
        let parsed = parse_requested_spec("lodash@^4.0.0");
        assert_eq!(parsed.name, "lodash");
        assert_eq!(parsed.range, "^4.0.0");
        assert!(parsed.protocol.is_none());
    }

    #[test]
    fn an_alias_spec_is_unaffected() {
        let parsed = parse_requested_spec("my-alias@npm:lodash@^4.0.0");
        assert_eq!(parsed.name, "my-alias");
        assert_eq!(parsed.range, "npm:lodash@^4.0.0");
    }
}
