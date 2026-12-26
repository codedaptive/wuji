use wuji_types::OplogError;

use verbs::lock::scoped_lock_report;
use verbs::report::{failure_report, ExitCode, Holder, Report};

const VERB: &str = "undo";
const KEPT: &str = "nothing was undone; the snapshot taken first is kept";

pub fn undo_error_report(error: &OplogError, holder: Holder) -> Report {
    match error {
        OplogError::MovedSince { op_id, refname, moved_by, .. } => {
            let (by, owner) = match moved_by {
                Some((op, actor)) => (format!("by op {op} of {actor}"), Some(actor.clone())),
                None => ("outside Wuji".to_string(), None),
            };
            refused(
                format!("op {op_id} cannot be undone: {refname} moved since, {by}"),
                owner,
                format!("ask {} about {refname}", holder.overseer()),
            )
        }
        OplogError::Protected { refname, by, .. } => refused(
            format!("{refname} is protected by {by}, and the undo is not a fast-forward of it"),
            Some(by.clone()),
            format!("ask {by} about {refname}"),
        ),
        OplogError::Mixed { op_id, refs, .. } => {
            let on = refs.first().map_or(String::new(), |(one, _)| format!(" on {}", one.refname));
            refused(
                format!("op {op_id} is open with its refs neither all moved nor all unmoved"),
                None,
                format!("ask {} to settle op {op_id}{on}", holder.overseer()),
            )
        }
        OplogError::EvidenceRecord { refname } => refused(
            format!("{refname} is an evidence record, which is never moved"),
            None,
            format!("leave {refname} as it is; ask {} if the op must still be undone", holder.overseer()),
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
        OplogError::StepRefused { why } => failure_report(VERB, &format!("refused by its step: {why}")),
        OplogError::Lock(lock) => {
            let mut report = scoped_lock_report(VERB, lock, "the undo did not run");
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
