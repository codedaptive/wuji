// codechi:test zut
use std::cell::Cell;
use std::path::{Path, PathBuf};

use oplog_memory::Memory;
use wuji_api::LockFiles;
use wuji_types::{LockError, LockName, LockRecord, PidState};

const LIVE: &str = "pid=8\nhost=here\nkey=work\nsince=1\n";
const DEAD: &str = "pid=7\nhost=here\nkey=work\nsince=1\n";
const ME: &str = "pid=9\nhost=here\nkey=work\nsince=1\n";

#[derive(Clone, Copy)]
enum Mode { Plain, Appears, AppearsStale, Vanishes }

struct Counting<'a> {
    memory: &'a Memory,
    publishes: Cell<usize>,
    mode: Mode,
}

impl LockFiles for Counting<'_> {
    fn path(&self, name: &str) -> PathBuf { self.memory.path(name) }
    fn list(&self) -> Result<Vec<String>, LockError> { self.memory.list() }
    fn remove(&self, name: &str) -> Result<bool, LockError> { self.memory.remove(name) }
    fn read(&self, name: &str) -> Result<Option<String>, LockError> { self.memory.read(name) }
    fn publish(&self, name: &str, text: &str) -> Result<bool, LockError> {
        self.publishes.set(self.publishes.get() + 1);
        match self.mode {
            Mode::Plain => self.memory.publish(name, text),
            Mode::Appears => {
                if self.publishes.get() == 3 {
                    self.memory.set_lock_text(name, LIVE);
                }
                Ok(false)
            }
            Mode::AppearsStale => match self.publishes.get() {
                1 | 2 => Ok(false),
                3 => {
                    self.memory.set_lock_text(name, DEAD);
                    Ok(false)
                }
                _ => self.memory.publish(name, text),
            },
            Mode::Vanishes => Ok(false),
        }
    }
}

fn record(pid: u32) -> LockRecord {
    LockRecord { pid, host: "here".into(), key: "work".into(), since: 1, start: None }
}

#[derive(Clone, Copy)]
enum Outcome { Held, Acquired, TakenOver, Contended }

#[test]
fn try_lock_reads_before_it_publishes() {
    let rows = [
        ("live holder", Some(LIVE), Mode::Plain, Outcome::Held, Some(0)),
        ("absent", None, Mode::Plain, Outcome::Acquired, Some(1)),
        ("stale holder", Some(DEAD), Mode::Plain, Outcome::TakenOver, None),
        ("holder appears in the last round", None, Mode::Appears, Outcome::Held, Some(3)),
        ("stale holder appears in the last round", None, Mode::AppearsStale, Outcome::TakenOver, Some(5)),
        ("keeps vanishing", None, Mode::Vanishes, Outcome::Contended, Some(3)),
    ];
    let mut failed = Vec::new();
    for (row, initial, mode, outcome, expected_publishes) in rows {
        let result = std::panic::catch_unwind(|| {
            let memory = Memory::new(Path::new("common"));
            memory.set_host_name(Ok("here".into()));
            memory.set_pid(9);
            memory.set_pid_state(8, PidState::Alive(None));
            memory.set_pid_state(7, PidState::Dead);
            if let Some(text) = initial { memory.set_lock_text("land.lock", text); }
            let files = Counting {
                memory: &memory, publishes: Cell::new(0), mode,
            };
            let store = wuji_api::OplogStore { locks: &files, ..memory.store() };
            let path = super::lock_path_in(store, &LockName::Land).unwrap();
            let result = super::try_lock::try_lock(store, &LockName::Land, &record(9));
            if let Some(expected) = expected_publishes {
                assert_eq!(files.publishes.get(), expected, "{row}: publish count");
            }
            match (outcome, result) {
                (Outcome::Held, Err(LockError::Held { path: actual, holder, removed_guards })) => {
                    assert_eq!(actual, path, "{row}: path");
                    assert_eq!(holder, record(8), "{row}: holder");
                    assert!(removed_guards.is_empty(), "{row}: removed guards");
                }
                (Outcome::Acquired | Outcome::TakenOver, Ok(lock)) => {
                    assert_eq!(lock.record, record(9), "{row}: record");
                    let expected = match outcome { Outcome::TakenOver => Some(record(7)), _ => None };
                    assert_eq!(lock.took_over, expected, "{row}: takeover");
                    assert_eq!(memory.read("land.lock").unwrap().as_deref(), Some(ME), "{row}: file");
                    if matches!(outcome, Outcome::TakenOver) {
                        assert_eq!(memory.read("land.lock.takeover").unwrap(), None, "{row}: guard");
                    }
                }
                (Outcome::Contended, Err(LockError::Contended { path: actual, .. })) => {
                    assert_eq!(actual, path, "{row}: path");
                }
                (_, actual) => panic!("{row}: unexpected result {actual:?}"),
            }
        });
        if result.is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
