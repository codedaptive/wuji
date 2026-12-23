// codechi:test zut
use git_memory::GitMemory;
use oplog::{acquire_lock_in, Log};
use oplog_memory::Memory;
use std::time::Duration;
use wuji_api::contract::LogOwner;
use wuji_api::{GitRepo, LogOps};
use wuji_types::{LockName, LockRecord, PidState};

struct Owner {
    git: GitMemory,
    memory: Memory,
}

fn fresh() -> Owner {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let memory = Memory::new(&git.common_dir().unwrap());
    Owner { git, memory }
}

impl LogOwner for Owner {
    type Log<'a> = Log<'a, GitMemory>;

    fn log(&self) -> Self::Log<'_> {
        Log::new(&self.git, self.memory.store())
    }
}

fn git(owner: &Owner) -> &GitMemory {
    &owner.git
}

fn hold(owner: &Owner, log: &Log<'_, GitMemory>, name: &LockName, key: &str) {
    let store = owner.memory.store();
    let pid = 2;
    owner.memory.set_pid_state(pid, PidState::Alive(None));
    let holder = LockRecord {
        pid,
        host: store.process.host_name().unwrap(),
        key: key.into(),
        since: log.unix_now(),
        start: None,
    };
    acquire_lock_in(store, name, &holder).unwrap();
}

wuji_api::contract_cases!(log_ops, fresh, git, hold);

#[test]
fn unix_now_reads_whole_store_seconds() {
    let owner = fresh();
    let log = owner.log();
    owner.memory.set_clock_times(42_999_999_999, Duration::ZERO);
    assert_eq!(log.unix_now(), 42);
}

#[test]
fn pids_tracks_the_bound_store() {
    let owner = fresh();
    let log = owner.log();
    let probe = log.pids();
    owner.memory.set_pid_state(9, PidState::Alive(Some(17)));
    assert_eq!(probe.pid_state(9), PidState::Alive(Some(17)));
    owner.memory.set_pid_state(9, PidState::Dead);
    assert!(!probe.pid_alive(9));
}
