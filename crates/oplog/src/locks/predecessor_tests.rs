// codechi:test zut
use super::predecessor::predecessor;
use super::record_for_tests::record_for_tests as record;
use super::{PidProbe, PidState};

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
