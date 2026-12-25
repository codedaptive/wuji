// codechi:test zut

use std::path::PathBuf;

use verbs::report::ExitCode::{self, Done, Failure, Refused};
use wuji_types::{
    CommitPathsError, CommitPathsFailure, CommitPathsOutcome, HookedCommitRefusal, IndexTreeError, Oid,
};

use super::commit_paths_step::commit_paths_step;

const TIP: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";
const ZONE_REF: &str = "refs/heads/zone/core";

type Stop = (bool, ExitCode, String, String, bool);

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn stop(went_well: bool, exit: ExitCode, outcome: &str, last_line: &str, remove_marker: bool) -> Result<Oid, Stop> {
    Err((went_well, exit, outcome.to_string(), last_line.to_string(), remove_marker))
}

#[test]
fn a_commit_goes_on_and_every_other_result_stops_with_its_report_and_marker() {
    let committed = CommitPathsOutcome::Committed { commit: oid(COMMIT), tree: oid(TIP) };
    let unmerged = IndexTreeError::Unmerged { paths: Vec::new() };
    let not_set = CommitPathsFailure::Paths(CommitPathsError::IndexNotSet { commit: oid(COMMIT), error: unmerged });
    let ignored = CommitPathsFailure::Paths(CommitPathsError::NotAdded { path: PathBuf::from("src/a.rs") });
    let hook = || {
        Err(CommitPathsFailure::HookRefused(HookedCommitRefusal { hook: "pre-commit", code: 1, output: String::new() }))
    };
    let nothing = "nothing was written and no ref moved";
    let same = format!("{ZONE_REF} at {TIP} already holds the named paths as the folder has them; {nothing}");
    let staged = "a stopped ccwuji commit-files left the named paths staged in the folder's index: src/a.rs";
    let unset =
        format!("commit {COMMIT} was written but the folder's index was not set for the named paths; no ref moved");
    let hooked = format!("no commit was written; {ZONE_REF} did not move and the folder's index is as it was");
    for (name, written, index_at_tip, expected) in [
        ("committed", Ok(committed), true, Ok(oid(COMMIT))),
        ("same at tip", Ok(CommitPathsOutcome::Same), true, stop(true, Done, "same", &same, true)),
        ("same staged", Ok(CommitPathsOutcome::Same), false, stop(true, Done, "same", staged, false)),
        ("index not set", Err(not_set), true, stop(false, Failure, "failed", &unset, false)),
        ("ignored path", Err(ignored), false, stop(false, Refused, "refused", nothing, true)),
        ("hook, at tip", hook(), true, stop(false, Refused, "refused", &hooked, true)),
        ("hook, not at tip", hook(), false, stop(false, Refused, "refused", &hooked, false)),
    ] {
        let actual = commit_paths_step(written, "core", &oid(TIP), index_at_tip, &[PathBuf::from("src/a.rs")]);
        let actual = actual.or_else(|(answer, remove_marker)| {
            let went_well = answer.is_ok();
            let report = answer.unwrap_or_else(|report| report);
            stop(went_well, report.exit, &report.outcome, report.lines.last().unwrap(), remove_marker)
        });
        assert_eq!(actual, expected, "{name}");
    }
}
