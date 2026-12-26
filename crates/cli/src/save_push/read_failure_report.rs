use verbs::report::{ExitCode, Report};
use wuji_types::Oid;

use super::{save_step_part, stopped_report, PushFacts};
use crate::join::PendingMove;
use crate::save::SavedLocal;

pub fn read_failure_report(
    local: Option<&SavedLocal>,
    finished: Option<&PendingMove>,
    checkout: Option<&str>,
    commit: Option<&Oid>,
    remote: &str,
    refname: &str,
    error: &str,
) -> Report {
    let (mut lines, fields) = save_step_part(local, finished, checkout);
    let reading = format!("reading {refname} before the push failed: {error}");
    lines.push(if local.is_some_and(|local| local.saved.written) {
        format!("the commit is saved here; {reading}")
    } else {
        reading
    });
    let report = Report {
        verb: "save-push".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines,
        owner: None,
        next: "ccwuji save-push".to_string(),
        fields,
    };
    stopped_report(
        report,
        &PushFacts {
            saved: local.map(|local| local.saved.saved.clone()).unwrap_or_default(),
            commit: commit.cloned(),
            remote: Some(remote.to_string()),
            refname: Some(refname.to_string()),
            reason: Some(error.to_string()),
            ..PushFacts::default()
        },
    )
}
