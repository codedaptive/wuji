// codechi:test zut
use std::time::Duration;

use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_types::{LockName, Oid, Op, OpPhase, RefMove};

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
        ("open intent, act succeeds", true, Ok(7), vec![("op-1", OpPhase::Failed)]),
        ("open intent, act refuses", true, Err(refusal), vec![("op-1", OpPhase::Failed)]),
        ("no open intent", false, Ok(7), vec![]),
    ];
    for (row, open, answer, closed) in rows {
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
        let act_answer = answer.clone();
        let (got, records) = locked_act_waiting(
            &log,
            &LockName::Land,
            "key-1",
            Duration::ZERO,
            &|_, _| panic!("{row}: the lock is free"),
            "join",
            None,
            || act_answer,
        );
        assert_eq!(got, answer, "{row}");
        let named: Vec<_> = records.iter().map(|record| (record.op_id.as_str(), record.phase)).collect();
        assert_eq!(named, closed, "{row}");
    }
}
