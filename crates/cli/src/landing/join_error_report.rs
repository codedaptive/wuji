use wuji_types::JoinError;

use super::landing_refusal;
use crate::join::fresh_replay;
use verbs::report::{commit_signing_report, failure_report, Report};

const NOTHING_MOVED: &str = "nothing moved";
const ONE_PARENT_NEXT: &str =
    "rewrite the zone's commits as one-parent commits with author dates, then repeat the same command";

pub(crate) fn join_error_report(verb: &str, error: &JoinError) -> Report {
    let refused = |line: String, owner: &str, next: String| {
        landing_refusal(verb, vec![line, NOTHING_MOVED.to_string()], owner, next)
    };
    let history = |line: String| refused(line, "the zone's history", ONE_PARENT_NEXT.to_string());
    match error {
        JoinError::Git(error) => commit_signing_report(verb, error, None)
            .unwrap_or_else(|| failed(verb, &format!("git failed while replaying a zone commit: {error}"))),
        JoinError::OntoMissing(commit) => refused(
            format!("commit {commit} does not exist here, so no zone commit can be replayed onto it"),
            "the repository's objects",
            format!("fetch or restore commit {commit}, then repeat the same command"),
        ),
        JoinError::TipMissing(refname) => refused(
            format!("{refname} does not exist, so it cannot be replayed"),
            "the repository's branches",
            format!("create {refname}, then repeat the same command"),
        ),
        JoinError::MergeCommit(commit) => history(format!("zone commit {commit} is a merge, so replay cannot take it")),
        JoinError::RootCommit(commit) => {
            history(format!("zone commit {commit} has no parent, so replay cannot take it"))
        }
        JoinError::EmptyAuthorDate(commit) => {
            history(format!("zone commit {commit} has an empty author date, so replay cannot take it"))
        }
        JoinError::TipNotReplayed(refname) => failed(verb, &format!("git's replay gave no update for {refname}")),
        JoinError::PausedOffLine { tip, .. } => {
            let (next, field) = fresh_replay(tip, None, "repeat the same command");
            Report { fields: vec![field], ..refused(error.to_string(), "the zone's coordinator", next) }
        }
    }
}

fn failed(verb: &str, what: &str) -> Report {
    let mut report = failure_report(verb, what);
    report.lines.push(NOTHING_MOVED.to_string());
    report
}
