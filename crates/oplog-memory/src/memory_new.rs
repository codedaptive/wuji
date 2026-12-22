use crate::state::State;
use crate::Memory;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;
use wuji_types::PidState;

impl Memory {
    pub fn new(common: &Path) -> Self {
        let pid = 1;
        Self {
            log_path: common.join("wuji/oplog.jsonl"),
            locks_path: common.join("wuji/locks"),
            state: Mutex::new(State {
                log: None,
                locks: Default::default(),
                pids: [(pid, PidState::Alive(None))].into(),
                pid,
                host: Ok("memory".into()),
                unix_nanos: 1_767_225_600_000_000_000,
                monotonic: Duration::ZERO,
                counter: 0,
                entropy: None,
                faults: Default::default(),
            }),
        }
    }
}
