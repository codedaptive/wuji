// codechi:test rit
use land::SquashRequestError;
use oplog::{OpPhase, OpRecord, OpResult};
use wuji_types::JoinError;

use super::squash_request_error_report;
use crate::report::{ExitCode, Report};

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash-request:refs/wuji/request-squash/core/task:op-7".to_string(),
        kind: "land-squash-request".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

fn refused(lines: &[&str], owner: &str, next: &str) -> Report {
    Report {
        verb: "squash".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn each_squash_request_error_is_its_report() {
    let rows = [
        (
            "OpFailed",
            SquashRequestError::OpFailed(record(OpPhase::Failed)),
            refused(
                &["op op-7 moved nothing: refs/wuji/request-squash/core/task was not at its expected value"],
                "the request squash ref",
                "repeat the same command; it reads the refs afresh",
            ),
        ),
        (
            "OpRepeated",
            SquashRequestError::OpRepeated(record(OpPhase::Done)),
            refused(
                &["op key land-squash-request:refs/wuji/request-squash/core/task:op-7 is already done in the op log, \
                   so this attempt did not move refs/wuji/request-squash/core/task"],
                "the op log",
                "repeat the same command",
            ),
        ),
        (
            "Join TipMissing",
            SquashRequestError::Join(JoinError::TipMissing("refs/heads/req/core/task".to_string())),
            refused(
                &["refs/heads/req/core/task does not exist, so it cannot be replayed", "nothing moved"],
                "the repository's branches",
                "create refs/heads/req/core/task, then repeat the same command",
            ),
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(squash_request_error_report("squash", "core", "task", &error), expected, "{name}");
    }
}
