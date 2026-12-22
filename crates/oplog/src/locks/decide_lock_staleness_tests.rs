// codechi:test zut
//! The staleness decision: only a dead holder on this host is stale.

use super::{decide_lock_staleness, LockRecord, LockStaleness, PidState};
use LockStaleness::{Held, Stale};
use PidState::{Alive, Dead, Zombie};

fn holder(host: &str, start: Option<u64>) -> LockRecord {
    LockRecord { pid: 4242, host: host.into(), key: "land".into(), since: 1763030400, start }
}

#[test]
fn dead_and_zombie_holders_are_stale_even_without_a_recorded_start() {
    for start in [None, Some(10)] {
        for state in [Dead, Zombie] {
            assert_eq!(decide_lock_staleness(&holder("omega", start), "omega", state), Stale);
        }
    }
}

#[test]
fn live_pid_is_stale_only_when_both_starts_are_known_and_differ() {
    for (recorded, observed, expected) in [
        (Some(10), Some(11), Stale),
        (Some(10), Some(9), Stale),
        (Some(10), Some(10), Held),
        (Some(10), None, Held),
        (None, Some(11), Held),
        (None, None, Held),
    ] {
        assert_eq!(decide_lock_staleness(&holder("omega", recorded), "omega", Alive(observed)), expected);
    }
}

#[test]
fn both_host_spellings_use_the_same_local_identity() {
    for (old, here) in [("omega", "OMEGA.local."), ("Omega.LOCAL", "omega"), ("OMEGA.", "omega")] {
        let record = holder(old, Some(10));
        assert_eq!(decide_lock_staleness(&record, here, Dead), Stale);
        assert_eq!(decide_lock_staleness(&record, here, Alive(Some(10))), Held);
        assert_eq!(decide_lock_staleness(&record, here, Alive(Some(11))), Stale);
    }
}

#[test]
fn another_host_is_held_whatever_the_local_pid_does() {
    for (old, here) in [("other", "omega"), ("omega.example", "omega"), ("omega.a", "omega.b"),
        ("omega.a.local", "omega.a")] {
        for start in [None, Some(10)] {
            for state in [Dead, Zombie, Alive(Some(11)), Alive(None)] {
                assert_eq!(decide_lock_staleness(&holder(old, start), here, state), Held);
            }
        }
    }
}
