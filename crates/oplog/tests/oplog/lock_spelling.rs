// codechi:test zit
//! ZIT: joins acquire_lock's real link(2) publication through two spellings of one store.

use crate::locks::holder;
use crate::support::{exiting_child, Fixture};
use oplog::{acquire_lock, release_lock, KillPidProbe, LockError, LockName, LockRecord, PidProbe};
use std::fs;

#[test]
fn longest_folder_id_is_taken_taken_over_and_released() {
    let f = Fixture::new();
    let id = "a".repeat(100);
    let name = LockName::Folder(id.clone());
    let locks = f.common.join("wuji").join("locks");
    let expected = locks.join(format!("folder-{id}.lock"));

    let mut exited = exiting_child();
    let dead_pid = exited.id();
    assert!(exited.wait().unwrap().success());
    assert!(!KillPidProbe.pid_alive(dead_pid));
    let dead = LockRecord { pid: dead_pid, ..holder("dead-folder-holder") };
    let stale = acquire_lock(&f.common, &name, &dead, &KillPidProbe).unwrap();
    assert_eq!(stale.path, expected);

    let me = holder("folder-holder");
    let taken = acquire_lock(&f.common, &name, &me, &KillPidProbe).unwrap();
    assert_eq!(taken.path, expected);
    assert_eq!(taken.took_over, Some(dead));
    assert_eq!(taken.record, me);
    assert_eq!(fs::read_dir(&locks).unwrap().count(), 1);

    release_lock(&taken).unwrap();
    assert!(!expected.exists());
    assert_eq!(fs::read_dir(&locks).unwrap().count(), 0);
}

#[test]
fn held_lock_refuses_acquire_through_another_spelling_of_the_store() {
    let cases = [
        ".. part",
        #[cfg(unix)]
        "symlinked folder",
        "case variant",
    ];
    for label in cases {
        let f = Fixture::new();
        let spelling = match label {
            ".. part" => f.common.join("..").join(f.common.file_name().unwrap()),
            #[cfg(unix)]
            "symlinked folder" => {
                let link = f.repo.path.join("common-link");
                std::os::unix::fs::symlink(&f.common, &link).unwrap();
                link
            }
            "case variant" => {
                let probe = f.common.join("case-probe");
                fs::write(&probe, b"probe").unwrap();
                let ignores_case = f.common.join("CASE-PROBE").exists();
                fs::remove_file(&probe).unwrap();
                if !ignores_case {
                    eprintln!("skip case variant: volume keeps case ({})", f.common.display());
                    continue;
                }
                f.repo.path.join(".GIT")
            }
            _ => unreachable!(),
        };
        let first = super::locks::holder("first-holder");
        let second = super::locks::holder("second-holder");
        let first_lock = acquire_lock(&f.common, &LockName::Land, &first, &KillPidProbe)
            .unwrap_or_else(|error| panic!("{label}: first acquire failed: {error:?}"));
        let bytes = fs::read(&first_lock.path).unwrap();
        match acquire_lock(&spelling, &LockName::Land, &second, &KillPidProbe) {
            Err(LockError::Held { holder, .. }) => assert_eq!(holder, first, "{label}: wrong holder"),
            other => panic!("{label}: expected Held, got {other:?}"),
        }
        assert_eq!(fs::read(&first_lock.path).unwrap(), bytes, "{label}: lock bytes changed");
        release_lock(&first_lock)
            .unwrap_or_else(|error| panic!("{label}: first release failed: {error:?}"));
        let next = acquire_lock(&spelling, &LockName::Land, &second, &KillPidProbe)
            .unwrap_or_else(|error| panic!("{label}: acquire after release failed: {error:?}"));
        release_lock(&next)
            .unwrap_or_else(|error| panic!("{label}: second release failed: {error:?}"));
        eprintln!("passed {label}");
    }
}
