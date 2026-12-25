// codechi:test zut
use super::claim_clear_guard::claim_clear_guard;
use super::folding::Folding;
use super::judged_lock::JudgedLock;
use super::takeover_guard::TakeoverGuard;
use wuji_types::{LockError, LockRecord, PidState};
use oplog_memory::Memory;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use wuji_api::LockFiles;

const DEAD: &str = "pid=7\nhost=here\nkey=work\nsince=1\n";
const LIVE: &str = "pid=8\nhost=here\nkey=work\nsince=1\n";
const ME: &str = "pid=9\nhost=here\nkey=work\nsince=1\n";
const GUARD: &str = "land.lock.takeover";
const CLAIM: &str = "folders.lock.takeover";

fn memory() -> Memory {
    let m = Memory::new(Path::new("common"));
    m.set_host_name(Ok("here".into()));
    m.set_pid(9);
    m.set_pid_state(8, PidState::Alive(None));
    m
}

fn record(pid: u32) -> LockRecord {
    LockRecord { pid, host: "here".into(), key: "work".into(), since: 1, start: None }
}

struct Refusing<'a>(&'a Memory);

impl LockFiles for Refusing<'_> {
    fn path(&self, name: &str) -> PathBuf { self.0.path(name) }
    fn list(&self) -> Result<Vec<String>, LockError> { self.0.list() }
    fn remove(&self, name: &str) -> Result<bool, LockError> { self.0.remove(name) }
    fn read(&self, name: &str) -> Result<Option<String>, LockError> { self.0.read(name) }
    fn publish(&self, _name: &str, _text: &str) -> Result<bool, LockError> { Ok(false) }
}

#[derive(Clone, Copy, Debug)]
enum Outcome {
    StandsAside,
    Claims,
    InProgress,
    Contended,
}

struct Row {
    row: &'static str,
    disk: &'static [(&'static str, &'static str)],
    dead: &'static [&'static str],
    guard: &'static str,
    folding: bool,
    refusing: bool,
    outcome: Outcome,
    after: &'static [(&'static str, &'static str)],
    claims: usize,
}

#[test]
fn claim_clear_guard_claims_or_stands_aside() {
    let rows = [
        Row {
            row: "dead guard in the same spelling",
            disk: &[(GUARD, DEAD), (CLAIM, ME)],
            dead: &[GUARD],
            guard: GUARD,
            folding: false,
            refusing: false,
            outcome: Outcome::StandsAside,
            after: &[(GUARD, DEAD), (CLAIM, ME)],
            claims: 1,
        },
        Row {
            row: "dead guard in a case variant on a folding disk",
            disk: &[(GUARD, DEAD), (CLAIM, ME)],
            dead: &[GUARD],
            guard: "LAND.lock.takeover",
            folding: true,
            refusing: false,
            outcome: Outcome::StandsAside,
            after: &[(GUARD, DEAD), (CLAIM, ME)],
            claims: 1,
        },
        Row {
            row: "free guard",
            disk: &[(CLAIM, ME)],
            dead: &["land.lock"],
            guard: GUARD,
            folding: false,
            refusing: false,
            outcome: Outcome::Claims,
            after: &[(GUARD, ME), (CLAIM, ME)],
            claims: 1,
        },
        Row {
            row: "guard already held",
            disk: &[(GUARD, LIVE), (CLAIM, ME)],
            dead: &["land.lock"],
            guard: GUARD,
            folding: false,
            refusing: false,
            outcome: Outcome::InProgress,
            after: &[(GUARD, LIVE)],
            claims: 0,
        },
        Row {
            row: "publish refused and nothing readable",
            disk: &[(CLAIM, ME)],
            dead: &["land.lock"],
            guard: GUARD,
            folding: false,
            refusing: true,
            outcome: Outcome::Contended,
            after: &[],
            claims: 0,
        },
    ];
    for row in rows {
        let m = memory();
        for (name, text) in row.disk {
            m.set_lock_text(name, text);
        }
        let folding = Folding(&m);
        let refusing = Refusing(&m);
        let files: &dyn LockFiles = if row.folding {
            &folding
        } else if row.refusing {
            &refusing
        } else {
            &m
        };
        let judged = JudgedLock {
            path: m.path("land.lock"),
            guard: None,
            dead: row.dead.iter().map(|name| (name.to_string(), record(7))).collect(),
        };
        let path = m.path(row.guard);
        let mut claims = vec![Some(TakeoverGuard(&m, CLAIM))];
        let result = claim_clear_guard(files, &judged, &path, &record(9), &mut claims);
        let reported = result.as_ref().map(|claim| claim.as_ref().map(|token| token.1));
        match (reported, row.outcome) {
            (Ok(None), Outcome::StandsAside) => {}
            (Ok(Some(name)), Outcome::Claims) => assert_eq!(name, row.guard, "{}", row.row),
            (Err(LockError::TakeoverInProgress { path, holder, removed_guards }), Outcome::InProgress) => {
                assert_eq!(path, &Path::new("common/wuji/locks").join(row.guard), "{}", row.row);
                assert_eq!(holder, &record(8), "{}", row.row);
                assert!(removed_guards.is_empty(), "{}", row.row);
            }
            (Err(LockError::Contended { path, removed_guards }), Outcome::Contended) => {
                assert_eq!(path.as_path(), Path::new("common/wuji/locks/land.lock"), "{}", row.row);
                assert!(removed_guards.is_empty(), "{}", row.row);
            }
            (other, outcome) => panic!("{}: {other:?} against {outcome:?}", row.row),
        }
        let after: BTreeMap<String, String> = row.after.iter()
            .map(|(name, text)| (name.to_string(), text.to_string())).collect();
        assert_eq!(m.lock_files(), after, "{}", row.row);
        assert_eq!(claims.len(), row.claims, "{}", row.row);
    }
}
