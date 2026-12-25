use crate::local_host_name::local_host_name;
use crate::{LockRecord, LockStaleness, PidState};

pub fn decide_lock_staleness(holder: &LockRecord, this_host: &str, state: PidState) -> LockStaleness {
    if !local_host_name(&holder.host).eq_ignore_ascii_case(local_host_name(this_host)) {
        return LockStaleness::Held;
    }
    match state {
        PidState::Dead | PidState::Zombie => LockStaleness::Stale,
        PidState::Alive(Some(start)) if holder.start.is_some_and(|old| old != start) => LockStaleness::Stale,
        PidState::Alive(_) => LockStaleness::Held,
    }
}
