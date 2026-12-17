// codechi:test zut
use std::cell::Cell;

use super::{decide_pid_state, PidState::{Alive, Dead, Zombie}};

#[test]
fn decide_pid_state_stops_at_the_first_answer() {
    let cases = [
        ("sysctl zombie", None, Some(Zombie), Ok(()), (Zombie, true, false)),
        ("ESRCH", None, None, Err(libc::ESRCH), (Dead, true, true)),
        ("EPERM", None, None, Err(libc::EPERM), (Alive(None), true, true)),
        (
            "sysctl start",
            None,
            Some(Alive(Some(1_700_000_000_123_456))),
            Ok(()),
            (Alive(Some(1_700_000_000_123_456)), true, false),
        ),
        ("pidinfo start", Some(Alive(Some(5))), Some(Zombie), Ok(()), (Alive(Some(5)), false, false)),
    ];
    let mut failures = Vec::new();
    for (case, pidinfo, sysctl, kill, expected) in cases {
        let fallback_called = Cell::new(false);
        let kill_called = Cell::new(false);
        let state = decide_pid_state(
            4242,
            || pidinfo,
            || {
                fallback_called.set(true);
                sysctl
            },
            |_| {
                kill_called.set(true);
                kill
            },
        );
        let actual = (state, fallback_called.get(), kill_called.get());
        if actual != expected {
            failures.push(format!("{case}: (state, sysctl, kill) {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
