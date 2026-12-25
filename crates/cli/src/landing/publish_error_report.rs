use wuji_types::{LandError, LandRefs, OpPhase, OplogError, PublishError};

use super::{
    checked_out_report, git_failure_line, hotfix_refusal_words, land_error_report, landing_refusal,
    landing_state_error_report, oplog_failure_report, squash_error_report, PUBLISH_AGAIN,
};
use verbs::lock::busy_lock_report;
use verbs::report::{failure_report, OutValue, Report};

const VERB: &str = "publish";
const EARLIER_STEP: &str = "an earlier step of this publish may already have run";

pub fn publish_error_report(error: &PublishError, refs: &LandRefs) -> Report {
    match error {
        PublishError::Squash(error) => squash_error_report(VERB, error),
        PublishError::Land(LandError::Oplog(OplogError::Lock(lock))) => busy_lock_report(VERB, lock, EARLIER_STEP),
        PublishError::Land(error) => land_error_report(VERB, error, &refs.integration_branch),
        PublishError::State(error) => landing_state_error_report(VERB, error),
        PublishError::Git(git) => {
            let mut report = failure_report(VERB, "git failed while reading or pushing to the remote, or reading a ref");
            report.lines.push(git_failure_line(git));
            report
        }
        PublishError::Oplog(OplogError::Lock(lock)) => busy_lock_report(VERB, lock, EARLIER_STEP),
        PublishError::Oplog(error @ OplogError::Git(_)) => oplog_failure_report(VERB, error),
        PublishError::Oplog(_) => failure_report(VERB, "the op log could not be written"),
        PublishError::CheckedOut { branch, paths } => {
            let mut report = checked_out_report(VERB, branch, paths);
            report.fields.push(("pushed".to_string(), OutValue::Bool(false)));
            report
        }
        PublishError::PushRefused { refname, refusal } => {
            let words = hotfix_refusal_words(refusal);
            let mut report = landing_refusal(
                VERB,
                vec![
                    format!("the remote {} refused the push of {refname}: {words}", refs.remote),
                    format!(
                        "the remote's {refname} is still at the landing's starting origin, and the landing is still \
                         in flight"
                    ),
                ],
                &format!("the remote {}", refs.remote),
                format!("clear what the remote refused, then {PUBLISH_AGAIN}"),
            );
            report.outcome = "push-refused".to_string();
            report.fields = vec![
                ("refname".to_string(), OutValue::Text(refname.clone())),
                ("refusal".to_string(), OutValue::Text(words)),
                ("pushed".to_string(), OutValue::Bool(false)),
            ];
            report
        }
        PublishError::RemoteMissing { remote, refname } => landing_refusal(
            VERB,
            vec![format!("{remote} has no {refname} to publish onto; nothing was pushed")],
            &format!("the remote {remote}"),
            format!("create {refname} on {remote}, then {PUBLISH_AGAIN}"),
        ),
        PublishError::PushIntent { op_id, phase: OpPhase::Intent } => landing_refusal(
            VERB,
            vec![format!(
                "the push intent {op_id} for this move is still open: a publish stopped between its steps, so nothing \
                 was pushed or changed"
            )],
            "the op log",
            format!("{PUBLISH_AGAIN}: a plain publish reads the remote and closes the intent"),
        ),
        PublishError::PushIntent { op_id, .. } => landing_refusal(
            VERB,
            vec![format!(
                "the push intent {op_id} for this move was already done when publish opened it, so nothing was pushed"
            )],
            "the op log",
            format!("check {}'s {}, then {PUBLISH_AGAIN}", refs.remote, refs.origin_branch),
        ),
    }
}
