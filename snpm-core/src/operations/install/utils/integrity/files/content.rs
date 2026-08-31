use super::super::super::types::IntegrityState;
use super::super::hashes::NO_PATCH_HASH;

pub(super) fn integrity_content(state: &IntegrityState) -> String {
    let mut content = format!(
        "lockfile: {}\npatches: {}\n",
        state.lockfile_hash, state.patch_hash
    );

    // Only a project with a mutable source carries this line. Projects without
    // one keep the previous content byte for byte, so upgrading snpm does not
    // invalidate every existing install.
    if has_transient_sources(state) {
        content.push_str(&format!("transient: {}\n", state.transient_hash));
    }

    content
}

fn has_transient_sources(state: &IntegrityState) -> bool {
    !state.transient_hash.is_empty() && state.transient_hash != NO_PATCH_HASH
}

pub(super) fn legacy_integrity_content(state: &IntegrityState) -> String {
    format!("lockfile: {}\n", state.lockfile_hash)
}
