// codechi:test zut
use super::folding::Folding;
use super::judge_lock::judge_lock;
use wuji_types::{LockError, LockRecord, PidState};
use oplog_memory::Memory;
use std::path::Path;
use wuji_api::{LockFiles, OplogStore};

const DEAD: &str = "pid=7\nhost=here\nkey=work\nsince=1\n";
const LIVE: &str = "pid=8\nhost=here\nkey=work\nsince=1\n";
const GUARD: &str = "land.lock.takeover";
const REAP: &str = "land.lock.takeover.reap-7-1";
const TICKET: &str = "land.lock.wait-4-0123456789abcdef0123456789abcdef";
const UPPER_TICKET: &str = "land.lock.wait-4-0123456789ABCDEF0123456789ABCDEF";
const LOWER_TICKET: &str = "join-cli.lock.wait-1-0123456789abcdef0123456789abcdef";
const VARIANTS: &[(&str, &str)] = &[
    ("join-Cli.lock", DEAD),
    ("join-cli.lock", DEAD),
    ("join-cli.lock.takeover", DEAD),
    (LOWER_TICKET, LIVE),
];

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

struct Row {
    row: &'static str,
    files: &'static [(&'static str, &'static str)],
    lock: &'static str,
    ignore: Option<&'static str>,
    folding: bool,
    dead: &'static [&'static str],
    guard: bool,
    held: Option<&'static str>,
}

#[test]
fn judge_lock_sorts_each_member_kind() {
    let rows = [
        Row {
            row: "dead lock",
            files: &[("land.lock", DEAD)],
            lock: "land.lock",
            ignore: None,
            folding: false,
            dead: &["land.lock"],
            guard: false,
            held: None,
        },
        Row {
            row: "dead takeover guard",
            files: &[(GUARD, DEAD)],
            lock: "land.lock",
            ignore: None,
            folding: false,
            dead: &[GUARD],
            guard: true,
            held: None,
        },
        Row {
            row: "dead reap guard",
            files: &[(REAP, DEAD)],
            lock: "land.lock",
            ignore: None,
            folding: false,
            dead: &[REAP],
            guard: false,
            held: None,
        },
        Row {
            row: "dead ticket",
            files: &[(TICKET, DEAD)],
            lock: "land.lock",
            ignore: None,
            folding: false,
            dead: &[TICKET],
            guard: false,
            held: None,
        },
        Row {
            row: "stray files",
            files: &[("folders.lock", DEAD), ("notes.txt", DEAD)],
            lock: "land.lock",
            ignore: None,
            folding: false,
            dead: &[],
            guard: false,
            held: None,
        },
        Row {
            row: "ignored ticket",
            files: &[("land.lock", DEAD), (TICKET, DEAD)],
            lock: "land.lock",
            ignore: Some(TICKET),
            folding: false,
            dead: &["land.lock"],
            guard: false,
            held: None,
        },
        Row {
            row: "uppercase ticket on a case-keeping disk",
            files: &[("land.lock", DEAD), (UPPER_TICKET, DEAD)],
            lock: "land.lock",
            ignore: None,
            folding: false,
            dead: &["land.lock", UPPER_TICKET],
            guard: false,
            held: None,
        },
        Row {
            row: "uppercase ticket on a folding disk",
            files: &[("land.lock", DEAD), (UPPER_TICKET, DEAD)],
            lock: "land.lock",
            ignore: None,
            folding: true,
            dead: &["land.lock", UPPER_TICKET],
            guard: false,
            held: None,
        },
        Row {
            row: "case variants beside a judged lock",
            files: VARIANTS,
            lock: "join-Cli.lock",
            ignore: None,
            folding: false,
            dead: &["join-Cli.lock"],
            guard: false,
            held: None,
        },
        Row {
            row: "case variant held by its own ticket",
            files: VARIANTS,
            lock: "join-cli.lock",
            ignore: None,
            folding: false,
            dead: &[],
            guard: false,
            held: Some("common/wuji/locks/join-cli.lock"),
        },
    ];
    for row in rows {
        let m = memory();
        for (name, text) in row.files {
            m.set_lock_text(name, text);
        }
        let disk = Folding(&m);
        let store = if row.folding { OplogStore { locks: &disk, ..m.store() } } else { m.store() };
        let path = m.path(row.lock);
        match (judge_lock(store, &path, "here", row.ignore), row.held) {
            (Ok(judged), None) => {
                let names: Vec<&str> = judged.dead.iter().map(|(name, _)| name.as_str()).collect();
                assert_eq!(names, row.dead, "{}", row.row);
                assert_eq!(judged.guard, row.guard.then(|| record(7)), "{}", row.row);
                assert_eq!(judged.path, Path::new("common/wuji/locks").join(row.lock), "{}", row.row);
            }
            (Err(LockError::Held { path, holder, removed_guards }), Some(held)) => {
                assert_eq!(path, Path::new(held), "{}", row.row);
                assert_eq!(holder, record(8), "{}", row.row);
                assert!(removed_guards.is_empty(), "{}", row.row);
            }
            (other, held) => panic!("{}: {other:?} against {held:?}", row.row),
        }
    }
}
