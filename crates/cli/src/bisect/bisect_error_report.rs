use wuji_types::{BisectError, CulpritError};

use crate::landing::landing_refusal;
use verbs::report::{failure_report, Report};

const VERB: &str = "bisect";

pub fn bisect_error_report(error: &BisectError) -> Report {
    match error {
        BisectError::OriginMissing { refname } => landing_refusal(
            VERB,
            vec![format!("{refname} does not exist, so bisect has no origin line to search")],
            "the repository's branches",
            format!("create {refname}, then repeat the same command"),
        ),
        BisectError::NotOnOrigin { failed, origin_branch } => landing_refusal(
            VERB,
            vec![format!(
                "the failed commit {failed} is not on {origin_branch}'s first-parent line, so it names no landing"
            )],
            "the commits named",
            format!(
                "name a failed commit on {origin_branch}'s first-parent line: ccwuji bisect <last pass> <failed> \
                 --timeout <seconds> --actor <name> -- <command>..."
            ),
        ),
        BisectError::OffTheLine { last_pass, failed } => landing_refusal(
            VERB,
            vec![format!(
                "the last passing commit {last_pass} is not on {failed}'s first-parent line, so the range names no \
                 landings"
            )],
            "the commits named",
            format!(
                "name a last passing commit on {failed}'s first-parent line: ccwuji bisect <last pass> {failed} \
                 --timeout <seconds> --actor <name> -- <command>..."
            ),
        ),
        BisectError::ProbeCouldNotRun { commit, error: _ } => landing_refusal(
            VERB,
            vec![format!(
                "the given command could not be run at {commit}, so its verdict there is unknown and the search stopped"
            )],
            "the given command",
            "check that the given command's program exists and can be run, then repeat the same command".to_string(),
        ),
        BisectError::Git(git) => {
            failure_report(VERB, &format!("git failed while reading origin's line or probing a commit: {git}"))
        }
        BisectError::Culprit(CulpritError::NotALanding { commit, parents }) => landing_refusal(
            VERB,
            vec![format!(
                "the first failing commit {commit} has {parents} parents, so it is not a landing (a landing has one \
                 or two)"
            )],
            &format!("the commit {commit}"),
            format!("inspect commit {commit} by hand: Wuji did not land it, so it names no squash"),
        ),
        BisectError::Culprit(CulpritError::Trailers(_)) => {
            failure_report(VERB, "the first failing landing's squash trailers could not be read")
        }
    }
}
