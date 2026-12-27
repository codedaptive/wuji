use wuji_types::{LockError, Oid, OplogError};

use crate::landing::protected_refusal;
use verbs::lock::scoped_lock_report;
use verbs::report::{failure_report, Report};

pub(crate) fn zone_commit_apply_report(verb: &str, zone_ref: &str, commit: &Oid, error: &OplogError) -> Report {
    match error {
        OplogError::Protected { refname, current, new, by } => {
            protected_refusal(verb, refname, current.as_ref(), new, by)
        }
        OplogError::Lock(
            lock @ (LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }),
        ) => scoped_lock_report(
            verb,
            lock,
            &format!(
                "the commit {commit} was written and the folder's index set for the named paths; {zone_ref} did not \
                 move"
            ),
        ),
        OplogError::Lock(_) => failure_report(
            verb,
            &format!(
                "the op log's lock could not be taken or released, so {zone_ref} may or may not have moved; the \
                 commit was written and the folder's index set for the named paths"
            ),
        ),
        OplogError::Git(git) => {
            let mut report = failure_report(verb, &format!("git failed inside the op log: {git}"));
            report.lines.push(format!(
                "the commit {commit} was written and the folder's index set for the named paths"
            ));
            report
        }
        _ => failure_report(
            verb,
            &format!(
                "the op log could not move {zone_ref} to {commit}; the commit was written and the folder's index set \
                 for the named paths"
            ),
        ),
    }
}
