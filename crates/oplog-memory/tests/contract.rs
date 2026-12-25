// codechi:test zut
use git_memory::GitMemory;
use oplog_memory::{LogMemory, Memory};
use wuji_api::contract::LogOwner;
use wuji_types::{LockName, LockRecord, PidState};
use std::path::Path;
use wuji_api::contract::StoreOwner;
use wuji_api::{contract_cases, LogOps, OplogStore};

struct Owner(Memory);

impl StoreOwner for Owner {
    fn store(&self) -> OplogStore<'_> {
        self.0.store()
    }
}

fn fresh() -> Owner {
    Owner(Memory::new(Path::new("common")))
}

fn write_log(owner: &Owner, bytes: &[u8]) {
    owner.0.set_log_bytes(bytes);
}

contract_cases!(op_log_file, fresh, write_log);
contract_cases!(lock_files, fresh);
contract_cases!(pid_probe, fresh);
contract_cases!(this_process, fresh);
contract_cases!(clock, fresh);
contract_cases!(entropy, fresh);

struct Logs {
    git: GitMemory,
}

impl LogOwner for Logs {
    type Log<'a> = LogMemory<'a, GitMemory>;

    fn log(&self) -> Self::Log<'_> {
        LogMemory::new(&self.git)
    }
}

fn git(owner: &Logs) -> &GitMemory {
    &owner.git
}

fn hold(_: &Logs, log: &LogMemory<'_, GitMemory>, name: &LockName, key: &str) {
    log.set_pid_state(4242, PidState::Alive(None));
    log.hold_lock(name, LockRecord {
        pid: 4242,
        host: LogOps::host_name(log).unwrap(),
        key: key.into(),
        since: 0,
        start: None,
    });
}

fn fresh_log() -> Logs {
    Logs { git: GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" }) }
}

contract_cases!(log_ops, fresh_log, git, hold);
