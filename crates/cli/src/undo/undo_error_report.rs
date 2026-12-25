//! undo_error_report: the report of an undo the op log refused or failed, one arm per OplogError, in the cli's own
//! words: no arm prints oplog's Display or an inner git or io error's, except that lock_report prints a lock error it
//! has no words for (any other lock error) through its own, and StepRefused prints its step's why as the step gave it.

use wuji_types::OplogError;

use verbs::lock::scoped_lock_report;
use verbs::report::{failure_report, ExitCode, Report};

const VERB: &str = "undo";
/// The snapshot is taken before oplog's undo, so a refusal or a held lock keeps it.
const KEPT: &str = "nothing was undone; the snapshot taken first is kept";

/// Refused (exit 3): MovedSince, naming the op, the ref and the op and actor that moved it (or that it moved outside
/// Wuji), to the zone's coordinator; Protected, to its protector; Mixed, an open op with its refs half moved,
/// whose next asks the zone's coordinator in words to settle the op (a repeat meets the same refs); EvidenceRecord,
/// a ref under refs/wuji/evidence/, which is never moved, its next to the zone's coordinator in words. Lock, the op
/// log's own lock, is scoped_lock_report's (held: busy, exit 4, naming the holder, "the undo did not run" in place
/// of "nothing ran"), then KEPT unless the report is a failure. Every other arm is failure_report, naming what failed;
/// StepRefused, which undo never receives (it runs no step), says "refused by its step: <why>".
pub fn undo_error_report(error: &OplogError) -> Report {
    match error {
        OplogError::MovedSince { op_id, refname, moved_by, .. } => {
            let (by, owner) = match moved_by {
                Some((op, actor)) => (format!("by op {op} of {actor}"), Some(actor.clone())),
                None => ("outside Wuji".to_string(), None),
            };
            refused(
                format!("op {op_id} cannot be undone: {refname} moved since, {by}"),
                owner,
                format!("ask the zone's coordinator about {refname}"),
            )
        }
        OplogError::Protected { refname, by, .. } => refused(
            format!("{refname} is protected by {by}, and the undo is not a fast-forward of it"),
            Some(by.clone()),
            format!("ask {by} about {refname}"),
        ),
        OplogError::Mixed { op_id, refs, .. } => {
            // An agent runs only the agent verbs, so the next is a request in words, not a harness command.
            let on = refs.first().map_or(String::new(), |(one, _)| format!(" on {}", one.refname));
            refused(
                format!("op {op_id} is open with its refs neither all moved nor all unmoved"),
                None,
                format!("ask the zone's coordinator to settle op {op_id}{on}"),
            )
        }
        OplogError::EvidenceRecord { refname } => refused(
            format!("{refname} is an evidence record, which is never moved"),
            None,
            format!("leave {refname} as it is; ask the zone's coordinator if the op must still be undone"),
        ),
        OplogError::Malformed { line: Some(line), .. } => {
            failure_report(VERB, &format!("line {line} of the op log is not a record Wuji wrote"))
        }
        OplogError::Malformed { line: None, .. } => failure_report(VERB, "the op log holds data Wuji did not write"),
        OplogError::Io { path, .. } => failure_report(
            VERB,
            &format!("the op log at {} could not be read or written", path.display()),
        ),
        OplogError::Git(_) => failure_report(VERB, "git failed while undoing"),
        OplogError::BadMove { refname, .. } => failure_report(
            VERB,
            &format!("the undo would move {refname}, which is not a ref name git accepts"),
        ),
        OplogError::NothingToUndo { refs } => failure_report(
            VERB,
            &format!("the op log holds no done op that moved {}", refs.join(", ")),
        ),
        OplogError::UnknownOp { op_id } => failure_report(VERB, &format!("op {op_id} is not in the op log")),
        OplogError::ValueUnknown { op_id, refname } => failure_report(
            VERB,
            &format!("the value of {refname} as of op {op_id} is unknown"),
        ),
        OplogError::NotOpen { op_id } => {
            failure_report(VERB, &format!("op {op_id} has no open intent in the op log"))
        }
        // Undo runs no step, so oplog never gives it one; the arm keeps the match exhaustive. oplog's Display is the
        // bare why, so the line says whose refusal it is.
        OplogError::StepRefused { why } => failure_report(VERB, &format!("refused by its step: {why}")),
        OplogError::Lock(lock) => {
            let mut report = scoped_lock_report(VERB, lock, "the undo did not run");
            // A failure may be a release after the undo ran (taking errors are failures too), so KEPT is left out.
            if report.exit != ExitCode::Failure {
                report.lines.push(KEPT.to_string());
            }
            report
        }
    }
}

fn refused(why: String, owner: Option<String>, next: String) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![why, KEPT.to_string()],
        owner,
        next,
        fields: Vec::new(),
    }
}
