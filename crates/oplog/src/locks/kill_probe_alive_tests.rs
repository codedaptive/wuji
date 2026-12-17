// codechi:test zut
//! Reading `kill(pid, 0)`: only ESRCH means dead; pid 0 and pids past pid_t are alive with no call.

use std::cell::Cell;

use super::kill_probe_alive;

/// (case, pid, what kill answers, expected alive, expected kill called)
type Row = (&'static str, u32, Result<(), i32>, bool, bool);

#[test]
fn kill_probe_alive_reads_errno_and_skips_unfit_pids() {
    let cases: &[Row] = &[
        ("pid 0", 0, Err(libc::ESRCH), true, false),
        ("pid u32::MAX", u32::MAX, Err(libc::ESRCH), true, false),
        ("pid i32::MAX + 1", 2_147_483_648, Err(libc::ESRCH), true, false),
        ("kill succeeds", 4242, Ok(()), true, true),
        ("ESRCH", 4242, Err(libc::ESRCH), false, true),
        ("EPERM", 4242, Err(libc::EPERM), true, true),
        ("EINVAL", 4242, Err(libc::EINVAL), true, true),
    ];
    let mut failures = Vec::new();
    for (case, pid, answer, expected_alive, expected_called) in cases {
        let called_with = Cell::new(None);
        let alive = kill_probe_alive(*pid, |p| {
            called_with.set(Some(p));
            *answer
        });
        if alive != *expected_alive {
            failures.push(format!("{case}: alive {alive}, expected {expected_alive}"));
        }
        let expected_arg = if *expected_called { Some(4242) } else { None };
        if called_with.get() != expected_arg {
            failures.push(format!("{case}: kill called with {:?}, expected {expected_arg:?}", called_with.get()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
