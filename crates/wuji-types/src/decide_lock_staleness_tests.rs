// codechi:test zut
use crate::{LockRecord, LockStaleness, PidState};

fn holder(host: &str, start: Option<u64>) -> LockRecord {
    LockRecord {
        pid: 1,
        host: host.to_owned(),
        key: "key".to_owned(),
        since: 1,
        start,
    }
}

#[test]
fn decide_lock_staleness() {
    use LockStaleness::{Held, Stale};
    use PidState::{Alive, Dead, Zombie};

    let cases = [
        ("different_host_dead", "b", None, "a", Dead, Held),
        ("local_suffix_dead", "a.local", None, "a", Dead, Stale),
        ("trailing_dot_dead", "a.", None, "a", Dead, Stale),
        ("same_host_zombie", "a", None, "a", Zombie, Stale),
        ("different_start", "a", Some(1), "a", Alive(Some(2)), Stale),
        ("same_start", "a", Some(1), "a", Alive(Some(1)), Held),
        ("holder_without_start", "a", None, "a", Alive(Some(1)), Held),
        ("alive_without_start", "a", Some(1), "a", Alive(None), Held),
    ];
    for (name, host, start, this_host, state, expected) in cases {
        assert_eq!(
            crate::decide_lock_staleness(&holder(host, start), this_host, state),
            expected,
            "{name}"
        );
    }
}
