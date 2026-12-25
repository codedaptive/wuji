// codechi:test zut
use std::{cell::Cell, time::Duration};

use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_types::{LockError, LockName, Oid, Op, OpPhase, RefMove};

use super::locked_zone;
use crate::report::ExitCode;

#[test]
fn the_records_recover_closed_come_back_beside_the_zone_answer() {
    let rows = [
        ("open intent, act succeeds", true, false, vec![("op-1", OpPhase::Failed)]),
        ("no open intent", false, false, vec![]),
        ("recovery stops after closing", true, true, vec![("op-1", OpPhase::Failed)]),
    ];
    for (row, open, stopped, closed) in rows {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let log = LogMemory::new(&git);
        if open {
            log.set_open_intent(
                &Op {
                    op_id: "op-1".into(),
                    key: "topic".into(),
                    kind: "move".into(),
                    actor: "tester".into(),
                    reason: "create topic".into(),
                    at: 10,
                    moves: vec![RefMove {
                        refname: "refs/heads/topic".into(),
                        old: None,
                        new: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
                    }],
                },
                &[],
            );
        }
        if stopped {
            log.fail_release_once(LockName::Oplog, LockError::BadRecord("release".into()));
        }
        let ran = Cell::new(false);
        let (got, records) = locked_zone(
            &log,
            "topic",
            "key-1",
            Duration::ZERO,
            &|_, _| panic!("{row}: the lock is free"),
            || {
                ran.set(true);
                Ok(())
            },
        );
        if stopped {
            let report = got.unwrap_err();
            assert_eq!(report.verb, "after-publish", "{row}");
            assert_eq!(report.exit, ExitCode::Failure, "{row}");
            assert!(report.lines.iter().any(|line| line.contains("lock record refused: release")), "{row}");
        } else {
            assert_eq!(got, Ok(None), "{row}");
        }
        assert_eq!(ran.get(), !stopped, "{row}");
        let named: Vec<_> = records.iter().map(|record| (record.op_id.as_str(), record.phase)).collect();
        assert_eq!(named, closed, "{row}");
    }
}
