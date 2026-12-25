// codechi:test zit
use super::locks::holder;
use oplog::{acquire_lock_in, decode_lock_record};
use wuji_types::{LockError, LockName, LockRecord, PidState};
use oplog_memory::Memory;
use std::path::Path;
use std::sync::{atomic::{AtomicUsize, Ordering}, Barrier};
use wuji_api::{OplogStore, PidProbe};

struct SynchronizedProbe<'a> {
    memory: &'a Memory,
    arrivals: AtomicUsize,
    barrier: Barrier,
}

impl PidProbe for SynchronizedProbe<'_> {
    fn pid_alive(&self, pid: u32) -> bool {
        self.memory.pid_alive(pid)
    }

    fn pid_state(&self, pid: u32) -> PidState {
        if pid == 8 && self.arrivals.fetch_add(1, Ordering::SeqCst) < 2 {
            self.barrier.wait();
        }
        self.memory.pid_state(pid)
    }
}

#[test]
fn racing_reapers_of_the_same_dead_guard_return_exactly_one_removal_and_one_winner() {
    let memory = Memory::new(Path::new("repo"));
    memory.set_pid_state(1, PidState::Alive(None));
    memory.set_pid_state(7, PidState::Dead);
    memory.set_pid_state(8, PidState::Dead);
    memory.set_lock_text("land.lock", "pid=7\nhost=Node\nkey=old\nsince=1\n");
    memory.set_lock_text("land.lock.takeover", "pid=8\nhost=Node\nkey=guard\nsince=2\n");
    let probe = SynchronizedProbe { memory: &memory, arrivals: AtomicUsize::new(0), barrier: Barrier::new(2) };
    let one = holder("one");
    let two = holder("two");
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(|| acquire_lock_in(OplogStore { pids: &probe, ..memory.store() }, &LockName::Land, &one));
        let second = scope.spawn(|| acquire_lock_in(OplogStore { pids: &probe, ..memory.store() }, &LockName::Land, &two));
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert!(probe.arrivals.load(Ordering::SeqCst) >= 2);
    let mut winners = Vec::new();
    let mut removals = Vec::new();
    let mut refusals = 0;
    for result in results {
        match result {
            Ok(lock) => {
                removals.extend(lock.removed_guards.clone());
                winners.push(lock);
            }
            Err(error) => {
                removals.extend_from_slice(error.removed_guards());
                assert!(matches!(error, LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }));
                refusals += 1;
            }
        }
    }
    assert_eq!(winners.len(), 1);
    assert_eq!(refusals, 1);
    assert_eq!(removals, [LockRecord { pid: 8, since: 2, ..holder("guard") }]);
    if let Some(stale) = &winners[0].took_over {
        assert_eq!(*stale, LockRecord { pid: 7, since: 1, ..holder("old") });
    }
    let files = memory.lock_files();
    assert_eq!(files.len(), 1);
    assert_eq!(decode_lock_record(&files["land.lock"]).unwrap(), winners[0].record);
}
