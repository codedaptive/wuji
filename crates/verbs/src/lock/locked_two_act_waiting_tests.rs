// codechi:test zut
use std::{cell::Cell, time::Duration};

use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_api::LogOps;
use wuji_types::LockName;

use super::locked_two_act_waiting;
use crate::report::ExitCode;

#[test]
fn one_or_two_locks_are_held_for_the_act() {
    let first = LockName::Join("a".into());
    let second = LockName::Join("z".into());
    for (case, other) in [("none", None), ("equal", Some(&first)), ("different", Some(&second))] {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let log = LogMemory::new(&git);
        let ran = Cell::new(false);
        let (answer, records) = locked_two_act_waiting(
            &log, (&first, other), "test", Duration::ZERO, &|_, _| panic!("unexpected notice"), "join", None,
            || {
                ran.set(true);
                assert!(log.with_lock::<(), (), _>(&first, "probe", || Ok(())).is_err(), "{case}");
                if case == "different" {
                    assert!(log.with_lock::<(), (), _>(&second, "probe", || Ok(())).is_err(), "{case}");
                }
                Ok(7)
            },
        );
        assert_eq!(answer, Ok(7), "{case}");
        assert!(ran.get(), "{case}");
        assert!(records.is_empty(), "{case}");
    }
}

#[test]
fn reversed_keys_take_the_lower_key_first() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let log = LogMemory::new(&git);
    let a = LockName::Join("a".into());
    let z = LockName::Join("z".into());
    log.with_lock::<(), (), _>(&a, "holder-a", || {
        log.with_lock::<(), (), _>(&z, "holder-z", || {
            let (answer, records) = locked_two_act_waiting(
                &log, (&z, Some(&a)), "test", Duration::ZERO, &|_, _| panic!("unexpected notice"),
                "join", Some("the checkout did not move"), || -> Result<(), _> { panic!("act must not run") },
            );
            let report = answer.unwrap_err();
            assert_eq!(report.exit, ExitCode::Busy);
            assert!(report.lines.iter().any(|line| line.contains("join-a.lock")), "{report:?}");
            assert!(report.lines.iter().any(|line| line.contains("the checkout did not move")), "{report:?}");
            assert!(records.is_empty());
            Ok(())
        }).unwrap();
        Ok(())
    }).unwrap();
}

#[test]
fn a_held_second_lock_refuses_without_running_the_act() {
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
    let log = LogMemory::new(&git);
    let a = LockName::Join("a".into());
    let z = LockName::Join("z".into());
    log.with_lock::<(), (), _>(&z, "holder", || {
        let ran = Cell::new(false);
        let (answer, records) = locked_two_act_waiting(
            &log, (&a, Some(&z)), "test", Duration::ZERO, &|_, _| panic!("unexpected notice"),
            "join", Some("the checkout did not move"), || { ran.set(true); Ok(()) },
        );
        let report = answer.unwrap_err();
        assert_eq!(report.exit, ExitCode::Busy);
        assert!(report.lines.iter().any(|line| line.contains("join-z.lock")), "{report:?}");
        assert!(report.lines.iter().any(|line| line.contains("the checkout did not move")), "{report:?}");
        assert!(!ran.get());
        assert!(records.is_empty());
        Ok(())
    }).unwrap();
}
