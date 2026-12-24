// codechi:test rit
use std::path::PathBuf;

use gitio::{HookedCommitRefusal, Oid};
use land::{HookedCommitSquashError, LandingStateError, SquashPartError};
use oplog::{OpPhase, OpRecord, OpResult, RefMove};
use wuji_types::JoinError;

use super::{hooked_squash_error_report, squash_part_error_report};
use crate::report::{ExitCode, Report};

const A: &str = "1111111111111111111111111111111111111111";

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash-part:refs/wuji/squash/core:op-7".to_string(),
        kind: "land-squash-part".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

/// The squash ref, then the zone branch: the first two moves of every land-squash-part op.
const BOTH: [&str; 2] = ["refs/wuji/squash/core", "refs/heads/zone/core"];
/// A replay record's ref, which a new order's op moves after the two.
const REPLAY: &str = "refs/wuji/replayed/core/1111111111111111111111111111111111111111";

/// A land-squash-part record whose moves are `refnames`, in order.
fn moves_record(phase: OpPhase, refnames: &[&str]) -> OpRecord {
    let moves = refnames
        .iter()
        .map(|refname| RefMove { refname: refname.to_string(), old: None, new: Oid::parse(A).unwrap() })
        .collect();
    OpRecord { moves, ..record(phase) }
}

fn report(exit: ExitCode, lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "squash".to_string(),
        outcome: if exit == ExitCode::Refused { "refused" } else { "failed" }.to_string(),
        exit,
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn each_squash_part_error_is_its_report() {
    let refusal = || {
        HookedCommitSquashError::Refused(HookedCommitRefusal {
            hook: "pre-commit",
            code: 7,
            output: "out\n".to_string(),
        })
    };
    let refused = |lines: &[&str], owner: &str, next: &str| report(ExitCode::Refused, lines, Some(owner), next);
    let failed = |lines: &[&str]| report(ExitCode::Failure, lines, None, "repeat the same command");
    let op_failed = refused(
        &["op op-7 moved nothing: refs/wuji/squash/core or refs/heads/zone/core was not at its expected value"],
        "the squash ref and the zone branch",
        "repeat the same command; it reads the refs afresh",
    );
    let op_repeated = refused(
        &["op key land-squash-part:refs/wuji/squash/core:op-7 is already done in the op log, so this attempt moved \
           neither refs/wuji/squash/core nor refs/heads/zone/core"],
        "the op log",
        "repeat the same command",
    );
    let rows = [
        ("Squash", SquashPartError::Squash(refusal()), hooked_squash_error_report("squash", &refusal())),
        (
            "State",
            SquashPartError::State(LandingStateError::Read {
                path: PathBuf::from("/r/.git/wuji/landing.json"),
                source: std::io::Error::other("disk gone"),
            }),
            failed(&["reading /r/.git/wuji/landing.json failed"]),
        ),
        (
            "Join TipNotReplayed",
            SquashPartError::Join(JoinError::TipNotReplayed("refs/heads/zone/core".to_string())),
            failed(&["git's replay gave no update for refs/heads/zone/core", "nothing moved"]),
        ),
        (
            "OpFailed",
            SquashPartError::OpFailed(moves_record(OpPhase::Failed, &BOTH)),
            op_failed.clone(),
        ),
        (
            "OpFailed with a replay record",
            SquashPartError::OpFailed(moves_record(OpPhase::Failed, &[BOTH[0], BOTH[1], REPLAY])),
            op_failed,
        ),
        (
            "OpRepeated",
            SquashPartError::OpRepeated(moves_record(OpPhase::Done, &BOTH)),
            op_repeated.clone(),
        ),
        (
            "OpRepeated with a replay record",
            SquashPartError::OpRepeated(moves_record(OpPhase::Done, &[BOTH[0], BOTH[1], REPLAY])),
            op_repeated,
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(squash_part_error_report("squash", &error), expected, "{name}");
    }
}
