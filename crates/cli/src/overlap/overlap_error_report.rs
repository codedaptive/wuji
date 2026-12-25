use wuji_types::JoinError;

use crate::join::fresh_replay;
use crate::landing::landing_refusal;
use verbs::report::{failure_report, Report};

const VERB: &str = "overlap";

pub fn overlap_error_report(error: &JoinError) -> Report {
    let what = match error {
        JoinError::Git(_) => "git failed while reading the requests' changed files".to_string(),
        JoinError::OntoMissing(commit) => format!("commit {commit} does not exist here"),
        JoinError::TipMissing(refname) => format!("{refname} does not exist"),
        JoinError::MergeCommit(commit) => format!("commit {commit} is a merge"),
        JoinError::RootCommit(commit) => format!("commit {commit} has no parent"),
        JoinError::EmptyAuthorDate(commit) => format!("commit {commit} has an empty author date"),
        JoinError::TipNotReplayed(refname) => format!("git gave no update for {refname}"),
        JoinError::PausedOffLine { tip, .. } => {
            let (next, field) = fresh_replay(tip, None, "repeat the same command");
            let report = landing_refusal(VERB, vec![error.to_string()], "the zone's coordinator", next);
            return Report { fields: vec![field], ..report };
        }
    };
    failure_report(VERB, &what)
}
