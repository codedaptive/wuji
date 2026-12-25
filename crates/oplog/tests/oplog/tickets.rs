// codechi:test zut
use oplog::acquire_lock_in;
use wuji_types::{LockError, LockName, LockRecord, PidState};
use oplog_memory::Memory;
use std::path::Path;

const FIRST: &str = "pid=7\nhost=node\nkey=first\nsince=8\nstart=12\n";
const OWNER: &str = "pid=9\nhost=node\nkey=owner\nsince=6\n";

fn waiter() -> LockRecord {
    LockRecord { pid: 1, host: "node".into(), key: "mine".into(), since: 11, start: None }
}

#[test]
fn live_predecessor_blocks_then_stale_ticket_is_removed() {
    for (name, file, stale) in [
        (LockName::Folders, "folders.lock", PidState::Dead),
        (LockName::Join("z".into()), "join-z.lock", PidState::Zombie),
        (LockName::Folder("a".into()), "folder-a.lock", PidState::Alive(Some(13))),
    ] {
        let memory = Memory::new(Path::new("repo"));
        let lock = Path::new("repo/wuji/locks").join(file);
        memory.set_lock_text(&format!("{file}.wait-7-ffffffffffffffffffffffffffffffff"), FIRST);
        memory.set_pid_state(7, PidState::Alive(Some(12)));
        let queued = memory.lock_files();
        let error = acquire_lock_in(memory.store(), &name, &waiter()).unwrap_err();
        assert!(matches!(&error, LockError::Contended { path, removed_guards }
            if path == &lock && removed_guards.is_empty()), "{error:?}");
        assert_eq!(memory.lock_files(), queued);
        memory.set_lock_text(file, OWNER);
        memory.set_pid_state(9, PidState::Dead);
        let before = memory.lock_files();
        let error = acquire_lock_in(memory.store(), &name, &waiter()).unwrap_err();
        assert!(matches!(error, LockError::Held { path, holder, removed_guards }
            if path == lock && holder.pid == 9 && holder.key == "owner" && holder.since == 6 && removed_guards.is_empty()));
        assert_eq!(memory.lock_files(), before);
        memory.set_pid_state(7, stale);
        let won = acquire_lock_in(memory.store(), &name, &waiter()).unwrap();
        assert_eq!(won.took_over.unwrap().pid, 9);
        assert_eq!(memory.lock_files(), [(file.into(), "pid=1\nhost=node\nkey=mine\nsince=11\n".into())].into());
    }
}

#[test]
fn ticket_order() {
    let memory = Memory::new(Path::new("repo"));
    let early = "folders.lock.wait-2-00000000000000000000000000000001";
    let live = "folders.lock.wait-2-00000000000000000000000000000002";
    let late = "folders.lock.wait-10-00000000000000000000000000000001";
    memory.set_pid_state(9, PidState::Dead);
    memory.set_pid_state(7, PidState::Alive(None));
    memory.set_lock_text(early, OWNER);
    memory.set_lock_text(live, FIRST);
    memory.set_lock_text(late, OWNER);
    memory.set_lock_text("join-z.lock.wait-1-00000000000000000000000000000001", "unrelated");
    memory.set_lock_text("folders.lock.wait-1-bad", "invalid");
    let mut expected = memory.lock_files();
    expected.remove(early);
    let result = acquire_lock_in(memory.store(), &LockName::Folders, &waiter());
    assert!(matches!(result, Err(LockError::Contended { .. })));
    assert_eq!(memory.lock_files(), expected);
}

#[test]
fn ticket_errors() {
    for (number, cause) in [(1, "malformed"), (u64::MAX, "ticket overflow"), (2, "no entropy")] {
        let memory = Memory::new(Path::new("repo"));
        let file = format!("folders.lock.wait-{number}-00000000000000000000000000000001");
        memory.set_lock_text(&file, "invalid");
        if cause == "no entropy" {
            memory.set_entropy(Err(std::io::Error::other("no entropy")));
        }
        let error = acquire_lock_in(memory.store(), &LockName::Folders, &waiter()).unwrap_err();
        match error {
            LockError::Malformed { path: Some(path), .. } if cause == "malformed" => {
                assert_eq!(path, Path::new("repo/wuji/locks").join(&file));
            }
            LockError::Io { path, source, .. } => {
                assert_eq!(path, Path::new("repo/wuji/locks/folders.lock"));
                assert_eq!(source.to_string(), cause);
            }
            other => panic!("{cause}: {other:?}"),
        }
        assert_eq!(memory.lock_files(), [(file, "invalid".into())].into());
    }
}

#[test]
fn bounded_wait() {
    use oplog::with_lock_notifying_in;
    use wuji_types::HeldLockError;
    use std::time::Duration;
    for held in [false, true] {
        let memory = Memory::new(Path::new("repo"));
        memory.set_clock_times(100_000_000_000, Duration::from_secs(2));
        memory.set_host_name(Ok("node".into()));
        memory.set_entropy(Ok(vec![0xab; 16]));
        memory.set_pid_state(7, PidState::Alive(None));
        memory.set_lock_text("folder-a.lock.wait-9-00000000000000000000000000000001", FIRST);
        if held {
            memory.set_lock_text("folder-a.lock", OWNER);
        }
        let before = memory.lock_files();
        let mut notices = Vec::new();
        let result = with_lock_notifying_in(
            memory.store(), &LockName::Folder("a".into()), "mine", Duration::from_millis(51),
            |holder| {
                notices.push(holder.pid);
                assert!(memory.lock_files().contains_key("folder-a.lock.wait-10-abababababababababababababababab"));
            },
            || -> Result<(), ()> { panic!("ran before the first ticket") },
        );
        if held {
            assert_eq!(notices, [9]);
            assert!(matches!(result, Err(HeldLockError::Lock(LockError::Held { holder, .. })) if holder.pid == 9));
        } else {
            assert!(notices.is_empty());
            assert!(matches!(result, Err(HeldLockError::Lock(LockError::Contended { .. }))));
        }
        assert_eq!(memory.store().clock.monotonic(), Duration::from_millis(2051));
        assert_eq!(memory.lock_files(), before);
    }
}
