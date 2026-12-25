//! The report of an `ccwuji guard install --chain` that land's check_chain stopped, in the cli's own words: land's and
//! gitio's Display texts are never printed.
//! chain_report_tests checks both arms against hand-written reports.

use wuji_types::ChainError;

use super::foreign_hook_report;
use verbs::report::{failure_report, Report};

const VERB: &str = "guard";

/// - HooksDir { chain, hooks_dir }: exit 3 Refused, outcome "refused", lines "the chain <chain> is the guard's hooks
///   folder <hooks_dir>, so Wuji's hooks would run themselves" and "nothing was written"; owner and next those of a
///   foreign hook (foreign_hook_report): the repository's own hooks go to their own folder, which is then the chain.
///   Fields: none.
/// - Git: failure_report, "git could not read the hooks folder or the worktree top".
pub fn chain_report(error: &ChainError) -> Report {
    match error {
        ChainError::HooksDir { chain, hooks_dir } => Report {
            outcome: "refused".to_string(),
            lines: vec![
                format!(
                    "the chain {} is the guard's hooks folder {}, so Wuji's hooks would run themselves",
                    chain.display(),
                    hooks_dir.display()
                ),
                "nothing was written".to_string(),
            ],
            ..foreign_hook_report(&[])
        },
        ChainError::Git(_) => failure_report(VERB, "git could not read the hooks folder or the worktree top"),
    }
}
