// codechi:test zut
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_types::{LockError, LockName, Oid, Op, OpPhase, RefMove};

use super::recover_into;
use crate::report::{ExitCode, Report};

#[test]
fn the_closed_records_are_kept_whether_recovery_ends_or_stops() {
    let stopped_report = Report {
        verb: "join".into(),
        exit: ExitCode::Failure,
        outcome: "failed".into(),
        lines: vec!["lock record refused: release; fix the host or op key given to the lock".into()],
        owner: None,
        next: "repeat the same command".into(),
        fields: Vec::new(),
    };
    let rows = [
        ("open intent", true, false, Ok(()), vec![("op-1", OpPhase::Failed)]),
        ("no open intent", false, false, Ok(()), vec![]),
        ("recovery stops after closing", true, true, Err(stopped_report), vec![("op-1", OpPhase::Failed)]),
    ];
    for (row, open, stopped, expected, closed) in rows {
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
        let mut recovered = Vec::new();
        assert_eq!(recover_into(&log, &mut recovered, "join"), expected, "{row}");
        let named: Vec<_> = recovered.iter().map(|record| (record.op_id.as_str(), record.phase)).collect();
        assert_eq!(named, closed, "{row}");
    }
}
