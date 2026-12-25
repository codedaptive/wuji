// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::LogOps;
use wuji_types::{LockError, LockName, LockRecord, PidState};

fn holder(pid: u32, host: &str, start: Option<u64>) -> LockRecord {
    LockRecord { pid, host: host.into(), key: "busy".into(), since: 7, start }
}

#[test]
fn clear_dead_locks() {
    use LockName::{Land, Rename};
    let here = |pid| holder(pid, "memory", None);
    for (row, locks, pids, held, want, kept) in [
        ("no locks", vec![], vec![], vec![], Ok(vec![]), vec![]),
        ("dead", vec![(Land, here(7))], vec![(7, PidState::Dead)], vec![],
            Ok(vec!["land.lock"]), vec![]),
        ("zombie", vec![(Land, here(7))], vec![(7, PidState::Zombie)], vec![],
            Ok(vec!["land.lock"]), vec![]),
        ("pid used again", vec![(Land, holder(7, "memory", Some(8)))],
            vec![(7, PidState::Alive(Some(9)))], vec![], Ok(vec!["land.lock"]), vec![]),
        ("alive", vec![(Land, here(7))], vec![(7, PidState::Alive(None))], vec![],
            Err(("land.lock", here(7))), vec![Land]),
        ("other host", vec![(Land, holder(7, "other-host", None))], vec![(7, PidState::Dead)],
            vec![], Err(("land.lock", holder(7, "other-host", None))), vec![Land]),
        ("two dead", vec![(Rename, here(8)), (Land, here(7))],
            vec![(7, PidState::Dead), (8, PidState::Dead)], vec![],
            Ok(vec!["land.lock", "rename.lock"]), vec![]),
        ("one dead, one alive", vec![(Land, here(7)), (Rename, here(8))],
            vec![(7, PidState::Dead), (8, PidState::Alive(None))], vec![],
            Err(("rename.lock", here(8))), vec![Land, Rename]),
        ("dead but held by the caller", vec![(Land, here(7))], vec![(7, PidState::Dead)],
            vec![Land], Ok(vec![]), vec![Land]),
    ] {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let log = LogMemory::new(&git);
        for (name, record) in &locks {
            log.hold_lock(name, record.clone());
        }
        for (pid, state) in pids {
            log.set_pid_state(pid, state);
        }

        match (log.clear_dead_locks(&held), want) {
            (Ok(cleared), Ok(files)) => assert_eq!(cleared, files, "{row}"),
            (Err(LockError::Held { path, holder, removed_guards }), Err((file, live))) => {
                assert_eq!(path, Path::new(file), "{row}");
                assert_eq!(holder, live, "{row}");
                assert!(removed_guards.is_empty(), "{row}");
            }
            (answer, want) => panic!("{row}: expected {want:?}, got {answer:?}"),
        }

        for (name, _) in &locks {
            let taken = log.with_lock(name, "after", || Ok::<_, ()>(())).is_ok();
            assert_eq!(taken, !kept.contains(name), "{row}: {name:?}");
        }
    }
}
