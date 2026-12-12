// codechi:test zut
//! The queue and retry loop over fake tickets, process state, lock attempts and time.

use super::{
    acquire_waiting::wait_for_lock, ticket::predecessor, AcquiredLock, LockError, LockName, LockRecord, PidProbe,
    PidState,
};
use std::cell::Cell;
use std::time::Duration;

struct Processes;
impl PidProbe for Processes {
    fn pid_alive(&self, pid: u32) -> bool {
        pid > 2
    }
    fn pid_state(&self, pid: u32) -> PidState {
        match pid {
            1 => PidState::Dead,
            2 => PidState::Zombie,
            3 => PidState::Alive(Some(11)),
            _ => PidState::Alive(Some(10)),
        }
    }
}

fn record(pid: u32) -> LockRecord {
    LockRecord {
        pid,
        start: Some(10),
        host: "omega".into(),
        key: format!("op-{pid}"),
        since: 1,
    }
}

#[test]
fn turns_follow_ticket_order_even_if_later_waiters_poll_first() {
    let mut queue = vec![(3, 2), (1, 5), (2, 8), (2, 7)];
    for next in [(1, 5), (2, 7), (2, 8), (3, 2)] {
        for &mine in &queue {
            let first = predecessor(
                mine,
                queue.clone(),
                "omega",
                &Processes,
                |(_, id)| Ok(Some(record(id as u32))),
                |_| panic!("live ticket"),
            )
            .unwrap();
            assert_eq!(first, (mine != next).then(|| record(next.1 as u32)));
        }
        queue.retain(|&id| id != next);
    }
}

#[test]
fn dead_zombie_reused_and_cancelled_tickets_do_not_cost_a_poll() {
    let mut removed = vec![];
    let first = predecessor(
        (5, 0),
        (1..=6).map(|n| (n, 0)).collect(),
        "OMEGA.local",
        &Processes,
        |(n, _)| Ok((n != 4).then(|| record(n as u32))),
        |(n, _)| {
            removed.push(n);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(first, None);
    assert_eq!(removed, [1, 2, 3]);
}

#[test]
fn one_notice_and_a_clipped_last_sleep_return_the_last_holder_at_the_bound() {
    for name in [LockName::Join("a".into()), LockName::Folders] {
        let clock = Cell::new(Duration::ZERO);
        let mut notices = vec![];
        let mut attempts = 0;
        let bound = Duration::from_millis(47);
        let result = wait_for_lock(
            &name,
            bound,
            |h| notices.push(h.pid),
            || {
                attempts += 1;
                Err(LockError::Held {
                    path: "a.lock".into(),
                    holder: record(10 + attempts),
                    removed_guards: vec![],
                })
            },
            || clock.get(),
            |d| clock.set(clock.get() + d),
        );
        assert_eq!(clock.get(), bound);
        assert_eq!(notices, [11]);
        assert_eq!(attempts, 3);
        assert!(matches!(result, Err(LockError::Held {holder, ..}) if holder == record(13)));
    }
}

#[test]
fn takeover_on_the_first_attempt_neither_sleeps_nor_announces_a_wait() {
    let won = AcquiredLock {
        path: "join-a.lock".into(),
        record: record(6),
        took_over: Some(record(2)),
        removed_guards: vec![],
    };
    let result = wait_for_lock(
        &LockName::Join("a".into()),
        Duration::ZERO,
        |_| panic!("notice"),
        || Ok(won.clone()),
        || Duration::ZERO,
        |_| panic!("sleep"),
    );
    assert_eq!(result.unwrap(), won);
}
