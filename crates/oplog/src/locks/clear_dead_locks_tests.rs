// codechi:test zut
use super::{clear_dead_locks_in, LockError, LockRecord, PidState};
use oplog_memory::Memory;
use std::path::{Path, PathBuf};
use wuji_api::{LockFiles, OplogStore};
use wuji_types::LockName;

const DEAD: &str = "pid=7\nhost=here\nkey=work\nsince=1\n";
const LIVE: &str = "pid=8\nhost=here\nkey=work\nsince=1\n";
const AWAY: &str = "pid=7\nhost=away\nkey=work\nsince=1\n";
const TICKET: &str = "land.lock.wait-4-0123456789abcdef0123456789abcdef";
const GUARD: &str = "land.lock.takeover";
const REAP: &str = "land.lock.takeover.reap-7-1";

fn memory() -> Memory {
    let m = Memory::new(Path::new("common"));
    m.set_host_name(Ok("here".into()));
    m.set_pid(9);
    m.set_pid_state(8, PidState::Alive(None));
    m
}

#[test]
fn empty_held_and_stray_files_are_untouched() {
    for names in [
        &[][..],
        &["land.lock", GUARD, TICKET, REAP],
        &["notes.txt", "x.lock.bogus"],
    ] {
        let m = memory();
        for name in names {
            m.set_lock_text(name, "not a record");
        }
        let before = m.lock_files();
        assert!(clear_dead_locks_in(m.store(), &[LockName::Land]).unwrap().is_empty(), "{names:?}");
        assert_eq!(m.lock_files(), before);
    }
}

#[test]
fn dead_files_are_sorted_and_claims_do_not_remain() {
    for reap in [REAP, "land.lock.takeover.reap-3-4"] {
        let m = memory();
        for name in [TICKET, GUARD, "land.lock", reap] {
            m.set_lock_text(name, DEAD);
        }
        assert_eq!(clear_dead_locks_in(m.store(), &[]).unwrap(), ["land.lock", GUARD, reap, TICKET]);
        assert!(m.lock_files().is_empty());
    }
}

#[test]
fn live_or_remote_records_refuse_without_removing_anything() {
    for (name, text, blocked, mixed) in [
        ("land.lock", LIVE, "land.lock", false),
        ("land.lock", LIVE, "land.lock", true),
        ("land.lock", AWAY, "land.lock", false),
        (TICKET, LIVE, "land.lock", true),
        (REAP, LIVE, "land.lock", true),
        (GUARD, LIVE, GUARD, true),
    ] {
        let m = memory();
        if mixed {
            m.set_lock_text("folders.lock", DEAD);
            m.set_lock_text("land.lock", DEAD);
        }
        m.set_lock_text(name, text);
        let before = m.lock_files();
        let (pid, host) = if text == AWAY { (7, "away") } else { (8, "here") };
        let expected = LockRecord { pid, host: host.into(), key: "work".into(), since: 1, start: None };
        let (path, holder, removed) = match clear_dead_locks_in(m.store(), &[]).unwrap_err() {
            LockError::Held { path, holder, removed_guards } if name != GUARD => (path, holder, removed_guards),
            LockError::TakeoverInProgress { path, holder, removed_guards } if name == GUARD => (path, holder, removed_guards),
            other => panic!("{name}: {other:?}"),
        };
        assert_eq!(path, Path::new("common/wuji/locks").join(blocked));
        assert_eq!(holder, expected);
        assert!(removed.is_empty());
        assert_eq!(m.lock_files(), before);
    }
}

#[test]
fn malformed_records_refuse_before_deletion() {
    for name in ["land.lock", TICKET, GUARD, REAP] {
        let m = memory();
        m.set_lock_text("folders.lock", DEAD);
        m.set_lock_text(name, "bad");
        let before = m.lock_files();
        assert!(matches!(clear_dead_locks_in(m.store(), &[]),
            Err(LockError::Malformed { path: Some(path), .. }) if path == Path::new("common/wuji/locks").join(name)));
        assert_eq!(m.lock_files(), before);
    }
}

struct Race<'a>(&'a Memory, &'a str);

impl LockFiles for Race<'_> {
    fn path(&self, name: &str) -> PathBuf { self.0.path(name) }
    fn list(&self) -> Result<Vec<String>, LockError> { self.0.list() }
    fn remove(&self, name: &str) -> Result<bool, LockError> { self.0.remove(name) }
    fn read(&self, name: &str) -> Result<Option<String>, LockError> { self.0.read(name) }
    fn publish(&self, name: &str, text: &str) -> Result<bool, LockError> {
        if name == "folders.lock.takeover" {
            self.0.set_lock_text(self.1, LIVE);
        }
        self.0.publish(name, text)
    }
}

#[test]
fn racing_taker_stops_all_removals_and_releases_claims() {
    for racing in [GUARD, REAP] {
        let m = memory();
        m.set_lock_text("folders.lock", DEAD);
        m.set_lock_text("land.lock", DEAD);
        let mut expected = m.lock_files();
        expected.insert(racing.into(), LIVE.into());
        let store = OplogStore { locks: &Race(&m, racing), ..m.store() };
        match clear_dead_locks_in(store, &[]).unwrap_err() {
            LockError::TakeoverInProgress { path, .. } if racing == GUARD => assert_eq!(path, m.path(GUARD)),
            LockError::Held { path, .. } if racing == REAP => assert_eq!(path, m.path("land.lock")),
            other => panic!("{racing}: {other:?}"),
        }
        assert_eq!(m.lock_files(), expected);
    }
}

struct Folding<'a>(&'a Memory);

impl Folding<'_> {
    fn spelled(&self, name: &str) -> String {
        self.0.lock_files().into_keys().find(|key| key.eq_ignore_ascii_case(name))
            .unwrap_or_else(|| name.to_owned())
    }
}

impl LockFiles for Folding<'_> {
    fn path(&self, name: &str) -> PathBuf { self.0.path(&self.spelled(name)) }
    fn list(&self) -> Result<Vec<String>, LockError> { self.0.list() }
    fn remove(&self, name: &str) -> Result<bool, LockError> { self.0.remove(&self.spelled(name)) }
    fn read(&self, name: &str) -> Result<Option<String>, LockError> { self.0.read(&self.spelled(name)) }
    fn publish(&self, name: &str, text: &str) -> Result<bool, LockError> {
        self.0.publish(&self.spelled(name), text)
    }
}

#[test]
fn case_variants_are_two_locks_on_a_case_keeping_disk() {
    for (held, dead_variant) in [
        (vec![], true),
        (vec![LockName::Join("cli".into())], false),
        (vec![LockName::Join("cli".into())], true),
    ] {
        let m = memory();
        m.set_lock_text("join-Cli.lock", LIVE);
        if dead_variant {
            m.set_lock_text("join-cli.lock", DEAD);
        }
        let before = m.lock_files();
        match clear_dead_locks_in(m.store(), &held).unwrap_err() {
            LockError::Held { path, holder, removed_guards } => {
                assert_eq!(path, Path::new("common/wuji/locks/join-Cli.lock"), "{held:?}");
                assert_eq!(holder, LockRecord { pid: 8, host: "here".into(), key: "work".into(), since: 1, start: None });
                assert!(removed_guards.is_empty());
            }
            other => panic!("{held:?}: {other:?}"),
        }
        assert_eq!(m.lock_files(), before);
    }
}

#[test]
fn dead_case_variants_are_judged_as_their_own_files_on_a_case_keeping_disk() {
    const LOWER_TICKET: &str = "join-cli.lock.wait-1-0123456789abcdef0123456789abcdef";
    for (files, expected) in [
        (
            vec![("join-Cli.lock", DEAD), ("join-cli.lock.takeover", DEAD), (LOWER_TICKET, LIVE)],
            Err("common/wuji/locks/join-cli.lock"),
        ),
        (
            vec![("join-Cli.lock", DEAD), ("join-cli.lock", DEAD)],
            Ok(vec!["join-Cli.lock", "join-cli.lock"]),
        ),
        (vec![("join-cli.lock", DEAD)], Ok(vec!["join-cli.lock"])),
    ] {
        let m = memory();
        for (name, text) in &files {
            m.set_lock_text(name, text);
        }
        let before = m.lock_files();
        match (clear_dead_locks_in(m.store(), &[]), expected) {
            (Ok(removed), Ok(names)) => {
                assert_eq!(removed, names, "{files:?}");
                assert!(m.lock_files().is_empty(), "{files:?}");
            }
            (Err(LockError::Held { path, holder, removed_guards }), Err(blocked)) => {
                assert_eq!(path, Path::new(blocked), "{files:?}");
                assert_eq!(holder, LockRecord { pid: 8, host: "here".into(), key: "work".into(), since: 1, start: None });
                assert!(removed_guards.is_empty(), "{files:?}");
                assert_eq!(m.lock_files(), before, "{files:?}");
            }
            (other, expected) => panic!("{files:?}: {other:?} against {expected:?}"),
        }
    }
}

#[test]
fn a_held_lock_is_skipped_under_any_spelling_the_disk_ignores() {
    let m = memory();
    for name in [
        "join-Cli.lock",
        "join-Cli.lock.takeover",
        "join-Cli.lock.wait-4-0123456789abcdef0123456789abcdef",
    ] {
        m.set_lock_text(name, "not a record");
    }
    let before = m.lock_files();
    let held = [LockName::Join("cli".into())];
    assert!(matches!(clear_dead_locks_in(m.store(), &held), Err(LockError::Malformed { .. })));
    let disk = Folding(&m);
    let store = OplogStore { locks: &disk, ..m.store() };
    assert!(clear_dead_locks_in(store, &held).unwrap().is_empty());
    assert_eq!(m.lock_files(), before);
}

#[test]
fn a_dead_ticket_is_listed_and_removed_under_its_exact_name() {
    const UPPER: &str = "land.lock.wait-4-0123456789ABCDEF0123456789ABCDEF";
    for folding in [false, true] {
        let m = memory();
        m.set_lock_text("land.lock", DEAD);
        m.set_lock_text(UPPER, DEAD);
        let disk = Folding(&m);
        let store = if folding { OplogStore { locks: &disk, ..m.store() } } else { m.store() };
        assert_eq!(clear_dead_locks_in(store, &[]).unwrap(), ["land.lock", UPPER], "folding {folding}");
        assert!(m.lock_files().is_empty(), "folding {folding}");
    }
}
