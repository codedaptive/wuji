// codechi:test zut
use std::{cell::Cell, time::Duration};

use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_types::{LockError, LockName, Oid, Op, OpPhase, RefMove};

use super::locked_act_waiting;
use crate::report::{ExitCode, Report};

#[test]
fn the_records_recover_closed_come_back_beside_the_answer() {
    let refusal = Report {
        verb: "join".into(),
        exit: ExitCode::Refused,
        outcome: "refused".into(),
        lines: vec!["the act refused".into()],
        owner: None,
        next: "fix it".into(),
        fields: Vec::new(),
    };
    let rows = [
        ("open intent, act succeeds", true, false, Ok(7), vec![("op-1", OpPhase::Failed)]),
        ("open intent, act refuses", true, false, Err(refusal), vec![("op-1", OpPhase::Failed)]),
        ("no open intent", false, false, Ok(7), vec![]),
        ("recovery stops after closing", true, true, Ok(7), vec![("op-1", OpPhase::Failed)]),
    ];
    for (row, open, stopped, answer, closed) in rows {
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
        let act_answer = answer.clone();
        let (got, records) = locked_act_waiting(
            &log,
            &LockName::Land,
            "key-1",
            Duration::ZERO,
            &|_, _| panic!("{row}: the lock is free"),
            "join",
            None,
            || {
                ran.set(true);
                act_answer
            },
        );
        if stopped {
            let report = got.unwrap_err();
            assert_eq!(report.verb, "join", "{row}");
            assert_eq!(report.exit, ExitCode::Failure, "{row}");
            assert!(report.lines.iter().any(|line| line.contains("lock record refused: release")), "{row}");
        } else {
            assert_eq!(got, answer, "{row}");
        }
        assert_eq!(ran.get(), !stopped, "{row}");
        let named: Vec<_> = records.iter().map(|record| (record.op_id.as_str(), record.phase)).collect();
        assert_eq!(named, closed, "{row}");
    }
}
