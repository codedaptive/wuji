use land::ReleaseError;
use verbs::report::{failure_report, Report};

use super::{policy_refusal_next, release_outcome_from, release_refusal_report, release_said, ReleaseOutcome};

pub(crate) fn release_error_report(verb: &str, error: &ReleaseError) -> Report {
    match error {
        ReleaseError::Git(error) => failure_report(verb, &error.to_string()),
        ReleaseError::Oplog(error) => failure_report(verb, &error.to_string()),
        ReleaseError::RefMissing { refname } => release_refusal_report(
            verb,
            ReleaseOutcome::Refused,
            vec![format!("{refname} does not exist; nothing was read or written")],
            format!("create {refname}, then repeat"),
        ),
        ReleaseError::Policy(refusal) => {
            let outcome = land::ReleaseOutcome::Policy(refusal.clone());
            release_refusal_report(
                verb,
                release_outcome_from(&outcome),
                release_said(&outcome, "").into_iter().collect(),
                policy_refusal_next(refusal),
            )
        }
    }
}
