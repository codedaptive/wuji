//! Whether the recorded holder could still be running. Never infer death from a different host's pid table.

use super::{LockRecord, LockStaleness, PidState};

pub(crate) fn decide_lock_staleness(holder: &LockRecord, this_host: &str, state: PidState) -> LockStaleness {
    if !local_name(&holder.host).eq_ignore_ascii_case(local_name(this_host)) {
        return LockStaleness::Held;
    }
    match state {
        PidState::Dead | PidState::Zombie => LockStaleness::Stale,
        PidState::Alive(Some(start)) if holder.start.is_some_and(|old| old != start) => LockStaleness::Stale,
        PidState::Alive(_) => LockStaleness::Held,
    }
}

/// Accept a DNS root dot and the single-label Bonjour alias. Keep all other domains distinct.
fn local_name(host: &str) -> &str {
    let name = host.strip_suffix('.').unwrap_or(host);
    match name.split_once('.') {
        Some((label, suffix)) if !label.is_empty() && suffix.eq_ignore_ascii_case("local") => label,
        _ => name,
    }
}
