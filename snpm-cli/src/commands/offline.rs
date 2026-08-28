use snpm_core::{OfflineMode, SnpmConfig};

/// Applies a command's offline flags to the config every fetch path consults.
///
/// The mode lives on the config rather than being threaded as a parameter
/// because resolution, metadata and the store each reach the network on their
/// own, and all three already receive the config.
pub(super) fn with_offline_mode(
    config: &SnpmConfig,
    offline: bool,
    prefer_offline: bool,
) -> SnpmConfig {
    let mode = if offline {
        OfflineMode::Offline
    } else if prefer_offline {
        OfflineMode::PreferOffline
    } else {
        return config.clone();
    };

    SnpmConfig {
        offline_mode: mode,
        ..config.clone()
    }
}
