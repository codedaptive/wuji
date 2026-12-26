use std::path::Path;

use verbs::report::{with_moved_first, Holder, Report};
use wuji_types::JoinRunError;

use super::resolve_refusal_report;
use crate::join::checkout_join_refusal_report;

pub(crate) fn checkout_resolve_refusal_report(
    error: &JoinRunError,
    branch: &str,
    parent: &str,
    moved: Option<&str>,
    own: Option<&Path>,
) -> Report {
    match error {
        JoinRunError::StateStale { expected, actual, state, .. } => {
            let at = match actual {
                Some(actual) => format!("{branch} is at {actual}"),
                None => format!("{branch} does not exist"),
            };
            let line = format!(
                "{at}, not at {expected} where the paused join left it, so {} no longer describes the checkout; the \
                 state file was kept and join moved no ref",
                state.display()
            );
            let report = resolve_refusal_report(error, moved, "ccwuji resolve", Holder::Checkout, own);
            Report { lines: with_moved_first(moved, vec![line]), ..report }
        }
        JoinRunError::NothingToResolve { .. }
        | JoinRunError::StillMarked(_)
        | JoinRunError::ConflictedPathIsFolder { .. }
        | JoinRunError::ConflictedPathRefused { .. }
        | JoinRunError::StateCorrupt { .. } => {
            resolve_refusal_report(error, moved, "ccwuji resolve", Holder::Checkout, own)
        }
        _ => checkout_join_refusal_report("resolve", error, branch, parent, moved, own),
    }
}
