use snpm_core::{HoistingMode, SnpmConfig};

/// Applies install flags that map onto configuration rather than onto the
/// install plan.
///
/// They live on the config because the paths that consult them - the script
/// policy, the linker's hoisting mode - already receive it, and threading a
/// parameter to each would say the same thing in more places.
pub(super) fn apply_install_flags(
    config: &SnpmConfig,
    ignore_scripts: bool,
    shamefully_hoist: bool,
) -> SnpmConfig {
    if !ignore_scripts && !shamefully_hoist {
        return config.clone();
    }

    SnpmConfig {
        ignore_scripts: config.ignore_scripts || ignore_scripts,
        hoisting: if shamefully_hoist {
            HoistingMode::All
        } else {
            config.hoisting
        },
        ..config.clone()
    }
}
