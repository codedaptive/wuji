// codechi:test zut

use std::path::PathBuf;

use verbs::report::ExitCode;
use wuji_types::{
    CommitPathsError, CommitPathsFailure, CommitPathsOutcome, HookedCommitRefusal, IndexTreeError, Oid,
};

use super::commit_paths_step::commit_paths_step;

const TIP: &str = "1111111111111111111111111111111111111111";
const COMMIT: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn a_commit_goes_on_and_every_other_result_stops_with_its_report_and_marker() {
    let hook = || {
        Err(CommitPathsFailure::HookRefused(HookedCommitRefusal { hook: "pre-commit", code: 1, output: String::new() }))
    };
    let not_set = CommitPathsError::IndexNotSet {
        commit: oid(COMMIT),
        error: IndexTreeError::Unmerged { paths: Vec::new() },
    };
    let ignored = CommitPathsError::NotAdded { path: PathBuf::from("src/a.rs") };
    let hook_line = "no commit was written; refs/heads/zone/core did not move and the folder's index is as it was";
    let same_line = "refs/heads/zone/core at 1111111111111111111111111111111111111111 already holds the named paths \
                     as the folder has them; nothing was written and no ref moved";
    let staged_line = "a stopped ccwuji commit-files left the named paths staged in the folder's index: src/a.rs";
    let not_set_line = "commit 2222222222222222222222222222222222222222 was written but the folder's index was not \
                        set for the named paths; no ref moved";
    let ignored_line = "nothing was written and no ref moved";
    let committed = CommitPathsOutcome::Committed { commit: oid(COMMIT), tree: oid(TIP) };
    for (name, written, index_at_tip, expected) in [
        ("committed", Ok(committed), true, Ok(oid(COMMIT))),
        ("same at tip", Ok(CommitPathsOutcome::Same), true, Err((true, ExitCode::Done, "same", same_line, true))),
        ("same staged", Ok(CommitPathsOutcome::Same), false, Err((true, ExitCode::Done, "same", staged_line, false))),
        (
            "index not set",
            Err(CommitPathsFailure::Paths(not_set)),
            true,
            Err((false, ExitCode::Failure, "failed", not_set_line, false)),
        ),
        (
            "ignored path",
            Err(CommitPathsFailure::Paths(ignored)),
            false,
            Err((false, ExitCode::Refused, "refused", ignored_line, true)),
        ),
        ("hook, at tip", hook(), true, Err((false, ExitCode::Refused, "refused", hook_line, true))),
        ("hook, not at tip", hook(), false, Err((false, ExitCode::Refused, "refused", hook_line, false))),
    ] {
        let actual = commit_paths_step(written, "core", &oid(TIP), index_at_tip, &[PathBuf::from("src/a.rs")]);
        let actual = actual.map_err(|(answer, remove_marker)| {
            let went_well = answer.is_ok();
            let report = answer.unwrap_or_else(|report| report);
            (went_well, report.exit, report.outcome, report.lines.last().cloned().unwrap(), remove_marker)
        });
        let expected = expected.map_err(|(went_well, exit, outcome, line, remove_marker)| {
            (went_well, exit, outcome.to_string(), line.to_string(), remove_marker)
        });
        assert_eq!(actual, expected, "{name}");
    }
}
