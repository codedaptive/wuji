// codechi:test zut
use oplog::{acquire_lock_in, lock_path_in, release_lock_in};
use wuji_types::{LockError, LockName, LockRecord, PidState};
use oplog_memory::Memory;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use wuji_api::{OplogStore, PidProbe};

pub(super) fn holder(key: &str) -> LockRecord {
    LockRecord { start: None, pid: 1, host: "Node".into(), key: key.into(), since: 100 }
}

#[test]
fn lock_paths() {
    let memory = Memory::new(Path::new("repo"));
    let max = "a".repeat(100);
    for (name, file) in [
        (LockName::Land, "land.lock"), (LockName::Rename, "rename.lock"),
        (LockName::Folders, "folders.lock"), (LockName::Oplog, "oplog.lock"),
        (LockName::Join("Z-1._".into()), "join-Z-1._.lock"),
        (LockName::Folder(".a b".into()), "folder-.a b.lock"),
        (LockName::Join(max.clone()), &format!("join-{max}.lock")),
        (LockName::Folder(max.clone()), &format!("folder-{max}.lock")),
    ] {
        assert_eq!(lock_path_in(memory.store(), &name).unwrap(), Path::new("repo/wuji/locks").join(file));
    }
    for bad in ["", ".", "..", "a/b", "a\\b", "\t", "é", &"a".repeat(101)] {
        for name in [LockName::Join(bad.into()), LockName::Folder(bad.into())] {
            assert!(matches!(lock_path_in(memory.store(), &name), Err(LockError::BadName(s)) if s == bad));
            assert!(matches!(acquire_lock_in(memory.store(), &name, &holder("me")), Err(LockError::BadName(s)) if s == bad));
        }
    }
    assert!(memory.lock_files().is_empty());
}

#[test]
fn acquire_fresh_directory_refuses_live_holder_then_release_removes_file() {
    for (name, file, start, extra) in [
        (LockName::Land, "land.lock", None, ""),
        (LockName::Rename, "rename.lock", Some(5), "start=5\n"),
        (LockName::Oplog, "oplog.lock", None, ""),
    ] {
        let memory = Memory::new(Path::new("repo"));
        memory.set_entropy(Err(std::io::Error::other("no ticket")));
        let me = LockRecord { start, ..holder("k=1") };
        let lock = acquire_lock_in(memory.store(), &name, &me).unwrap();
        assert_eq!(lock.path, Path::new("repo/wuji/locks").join(file));
        assert_eq!(lock.record, me);
        assert_eq!(lock.took_over, None);
        assert!(lock.removed_guards.is_empty());
        let error = acquire_lock_in(memory.store(), &name, &holder("other")).unwrap_err();
        assert!(matches!(error, LockError::Held { path, holder, .. } if path == lock.path && holder == me));
        assert_eq!(memory.lock_files(), [(file.into(), format!("pid=1\nhost=Node\nkey=k=1\nsince=100\n{extra}"))].into());
        release_lock_in(memory.store(), &lock).unwrap();
        assert!(memory.lock_files().is_empty());
        assert!(matches!(release_lock_in(memory.store(), &lock), Err(LockError::NotOurs { holder: None, .. })));
    }
}

#[test]
fn bad_record() {
    let memory = Memory::new(Path::new("repo"));
    for bad in ["", "a\rb", "a\nb"] {
        for me in [holder(bad), LockRecord { host: bad.into(), ..holder("me") }] {
            assert!(matches!(acquire_lock_in(memory.store(), &LockName::Land, &me), Err(LockError::BadRecord(_))));
        }
    }
    assert!(memory.lock_files().is_empty());
}

#[test]
fn staleness() {
    use PidState::{Alive, Dead, Zombie};
    for (host, start, state, stale) in [
        ("NODE.local.", None, Dead, true), ("node.", None, Zombie, true),
        ("node", Some(3), Alive(Some(4)), true), ("node", Some(3), Alive(Some(3)), false),
        ("node", None, Alive(Some(4)), false), ("node", Some(3), Alive(None), false),
        ("node.org", None, Dead, false), ("node.org.local", None, Dead, false),
    ] {
        let memory = Memory::new(Path::new("repo"));
        let old = LockRecord { pid: 7, host: host.into(), start, ..holder("old") };
        memory.set_pid_state(7, state);
        let name = LockName::Folder("a".repeat(100));
        let previous = acquire_lock_in(memory.store(), &name, &old).unwrap();
        let result = acquire_lock_in(memory.store(), &name, &holder("new"));
        if !stale {
            assert!(matches!(result, Err(LockError::Held { holder, .. }) if holder == old), "{host} {state:?}");
            continue;
        }
        let won = result.unwrap();
        assert_eq!(won.took_over, Some(old));
        assert!(matches!(release_lock_in(memory.store(), &previous), Err(LockError::NotOurs { holder: Some(h), .. }) if h == won.record));
        release_lock_in(memory.store(), &won).unwrap();
        assert!(memory.lock_files().is_empty());
    }
}

struct ReplacingProbe<'a> {
    memory: &'a Memory,
    replaced: AtomicBool,
}

impl PidProbe for ReplacingProbe<'_> {
    fn pid_alive(&self, pid: u32) -> bool {
        self.memory.pid_alive(pid)
    }

    fn pid_state(&self, pid: u32) -> PidState {
        if pid == 8 && !self.replaced.swap(true, Ordering::SeqCst) {
            self.memory.set_lock_text("land.lock", "pid=1\nhost=Node\nkey=competing\nsince=100\n");
        }
        self.memory.pid_state(pid)
    }
}

#[test]
fn a_removed_guard_is_returned_and_can_be_logged_even_when_acquire_then_refuses() {
    use crate::support::StandIns;
    use oplog::{decode_lock_record, read_op_log_in, with_lock_in};
    use wuji_types::{HeldLockError, OpPhase};

    for logging in [false, true] {
        let f = StandIns::new();
        let memory = &f.memory;
        memory.set_host_name(Ok("Node".into()));
        memory.set_pid_state(1, PidState::Alive(None));
        memory.set_pid_state(7, PidState::Dead);
        memory.set_pid_state(8, PidState::Dead);
        memory.set_lock_text("land.lock", "pid=7\nhost=Node\nkey=old\nsince=1\n");
        memory.set_lock_text("land.lock.takeover", "pid=8\nhost=Node\nkey=guard\nsince=2\n");
        let probe = ReplacingProbe { memory, replaced: AtomicBool::new(false) };
        let store = OplogStore { pids: &probe, ..memory.store() };
        let error = if logging {
            match with_lock_in(&f.git, store, &LockName::Land, "mine", || -> Result<(), ()> { panic!("work ran") }) {
                Err(HeldLockError::Lock(error)) => error,
                other => panic!("expected lock refusal: {other:?}"),
            }
        } else {
            acquire_lock_in(store, &LockName::Land, &holder("mine")).unwrap_err()
        };
        assert!(probe.replaced.load(Ordering::SeqCst));
        assert_eq!(error.removed_guards(), &[LockRecord { pid: 8, since: 2, ..holder("guard") }]);
        assert!(matches!(&error, LockError::Held { path, holder: held, .. }
            if *path == memory.store().locks.path("land.lock") && *held == holder("competing")));
        let files = memory.lock_files();
        assert_eq!(files.len(), 1);
        assert_eq!(decode_lock_record(&files["land.lock"]).unwrap(), holder("competing"));
        if logging {
            let rows = read_op_log_in(store).unwrap().records;
            assert_eq!(rows.iter().map(|r| (r.kind.as_str(), r.phase)).collect::<Vec<_>>(), [
                ("takeover-guard-removal", OpPhase::Intent), ("takeover-guard-removal", OpPhase::Done),
            ]);
            let guard = memory.store().locks.path("land.lock.takeover");
            let reason = format!("removed the stale takeover guard {} left by pid 8 on host Node, held for key guard", guard.display());
            assert_eq!(rows[0].reason, reason);
            assert_eq!(rows[1].reason, reason);
        }
    }
}

#[test]
fn takeover_guards() {
    use PidState::{Alive, Dead, Zombie};
    for (host, state, reap, blocked) in [
        ("Node", Alive(None), false, true), ("other", Dead, false, true),
        ("Node", Dead, true, true), ("Node", Dead, false, false), ("Node", Zombie, false, false),
    ] {
        let memory = Memory::new(Path::new("repo"));
        memory.set_pid_state(7, Dead);
        memory.set_pid_state(8, state);
        memory.set_lock_text("land.lock", "pid=7\nhost=Node\nkey=old\nsince=1\n");
        memory.set_lock_text("land.lock.takeover", &format!("pid=8\nhost={host}\nkey=guard\nsince=2\n"));
        if reap {
            memory.set_lock_text("land.lock.takeover.reap-8-2", "pid=9\nhost=Node\nkey=reap\nsince=3\n");
        }
        let before = memory.lock_files();
        let result = acquire_lock_in(memory.store(), &LockName::Land, &holder("mine"));
        if blocked {
            let expected = if reap { "reap" } else { "guard" };
            assert!(matches!(result, Err(LockError::TakeoverInProgress { holder, removed_guards, .. })
                if holder.key == expected && removed_guards.is_empty()));
            assert_eq!(memory.lock_files(), before);
        } else {
            let won = result.unwrap();
            assert_eq!(won.removed_guards, [LockRecord { pid: 8, since: 2, ..holder("guard") }]);
            assert_eq!(won.took_over.unwrap().key, "old");
            assert_eq!(memory.lock_files(), [("land.lock".into(), "pid=1\nhost=Node\nkey=mine\nsince=100\n".into())].into());
        }
    }
}
