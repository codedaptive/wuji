// codechi:test rit
//! chain_report: a chain that is the hooks folder refused naming both, and a git failure in the cli's own words.

use std::path::PathBuf;

use land::ChainError;
use wuji_types::GitError;

use super::chain_report;
use crate::report::{ExitCode, Report};

#[test]
fn a_chain_that_is_the_hooks_folder_is_refused_and_a_git_failure_is_a_failure() {
    let cases = [
        (
            ChainError::HooksDir { chain: PathBuf::from(".git/hooks"), hooks_dir: PathBuf::from("/r/.git/hooks") },
            Report {
                verb: "guard".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "the chain .git/hooks is the guard's hooks folder /r/.git/hooks, so Wuji's hooks would run \
                     themselves"
                        .to_string(),
                    "nothing was written".to_string(),
                ],
                owner: Some("the repository's own hooks".to_string()),
                next: "move the repository's own hooks to their own folder, then ccwuji guard install --actor <name> \
                       --chain <that folder>"
                    .to_string(),
                fields: Vec::new(),
            },
        ),
        (
            ChainError::Git(GitError::refusal(vec!["rev-parse".to_string()], "fatal: gitio text 7731")),
            Report {
                verb: "guard".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec!["git could not read the hooks folder or the worktree top".to_string()],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(chain_report(&error), expected, "{error:?}");
    }
}
