// codechi:test zut

use std::path::{Path, PathBuf};

use verbs::report::ExitCode;
use wuji_types::{ApplyOutcome, Oid, OpPhase, OpRecord, OplogError, RefMove};

use super::apply_zone_commit::apply_zone_commit;

const TIP: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";
const RECORDED: &str = "3333333333333333333333333333333333333333";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn record(phase: OpPhase, refname: &str) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "commit-files:k1".to_string(),
        kind: "commit-files".to_string(),
        actor: "42@host".to_string(),
        reason: "a reason".to_string(),
        at: 1700,
        phase,
        moves: vec![RefMove { refname: refname.to_string(), old: Some(oid(TIP)), new: oid(RECORDED) }],
        result: None,
    }
}

#[test]
fn each_apply_result_has_its_report_and_marker() {
    let zone_ref = "refs/heads/zone/core";
    let recorded_line = "committed 1 named path as 3333333333333333333333333333333333333333: refs/heads/zone/core \
                         moved from 1111111111111111111111111111111111111111 to \
                         3333333333333333333333333333333333333333";
    let commit_line = "committed 1 named path as 2222222222222222222222222222222222222222: refs/heads/zone/core \
                       moved from 1111111111111111111111111111111111111111 to \
                       2222222222222222222222222222222222222222";
    let failed_line = "zone/core moved since it was read at 1111111111111111111111111111111111111111, so no ref moved";
    let error_line = "the op log could not move refs/heads/zone/core to 2222222222222222222222222222222222222222; \
                      the commit was written and the folder's index set for the named paths";
    let done = record(OpPhase::Done, zone_ref);
    let other_ref = record(OpPhase::Done, "refs/heads/zone/other");
    let malformed = OplogError::Malformed { line: Some(3), reason: "oplog reason text".to_string() };
    for (name, applied, went_well, exit, outcome, line, remove_marker) in [
        ("done", Ok(ApplyOutcome::Done(done.clone())), true, ExitCode::Done, "committed", recorded_line, true),
        ("repeated", Ok(ApplyOutcome::Repeated(done)), true, ExitCode::Done, "committed", recorded_line, true),
        ("no zone move", Ok(ApplyOutcome::Done(other_ref)), true, ExitCode::Done, "committed", commit_line, true),
        (
            "failed",
            Ok(ApplyOutcome::Failed(record(OpPhase::Failed, zone_ref))),
            false,
            ExitCode::Refused,
            "refused",
            failed_line,
            false,
        ),
        ("op log error", Err(malformed), false, ExitCode::Failure, "failed", error_line, false),
    ] {
        let paths = [PathBuf::from("src/a.rs")];
        let (answer, removed) =
            apply_zone_commit(applied, "core", Path::new("/w/core"), &oid(TIP), &oid(COMMIT), &paths);
        assert_eq!((answer.is_ok(), removed), (went_well, remove_marker), "{name}");
        let report = answer.unwrap_or_else(|report| report);
        assert_eq!((report.exit, report.outcome.as_str(), report.lines[0].as_str()), (exit, outcome, line), "{name}");
    }
}
