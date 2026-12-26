use std::path::Path;

use verbs::report::{with_moved_first, ExitCode, Holder, Report};
use wuji_types::{FolderError, JoinError, JoinRunError, OplogError};

use crate::join::join_refusal_report;
use crate::upkeep::folders_error_report;

pub(crate) fn checkout_join_refusal_report(
    verb: &str,
    error: &JoinRunError,
    branch: &str,
    parent: &str,
    moved: Option<&str>,
    own: Option<&Path>,
) -> Report {
    let refused = |line: String, next: String| Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: with_moved_first(moved, vec![line]),
        owner: Some(Holder::Checkout.owner().to_string()),
        next,
        fields: Vec::new(),
    };
    let report = join_refusal_report(verb, error, moved, Holder::Checkout, own);
    match error {
        JoinRunError::ZoneMissing(_) => {
            let missing = folders_error_report(verb, &FolderError::ParentMissing { parent: parent.to_string() });
            Report { lines: with_moved_first(moved, missing.lines), ..missing }
        }
        JoinRunError::RequestMissing(_) => refused(
            format!("{branch} does not exist; nothing to join"),
            "make the checkout again, then ccwuji join".to_string(),
        ),
        JoinRunError::Unrelated { .. } => refused(
            format!("{branch} shares no history with {parent}; join refuses and moved no ref"),
            format!("cut the checkout again from {parent}"),
        ),
        JoinRunError::Replay(JoinError::MergeCommit(_) | JoinError::RootCommit(_) | JoinError::EmptyAuthorDate(_)) => {
            refused(
                error.to_string(),
                "rewrite the checkout's commits as one-parent commits with author dates, then ccwuji join".to_string(),
            )
        }
        JoinRunError::Oplog(OplogError::Protected { refname, .. }) => Report {
            owner: Some(format!("whoever moved {refname}")),
            next: format!("read what moved it with ccwuji log --ref {refname}, then ccwuji join"),
            ..report
        },
        JoinRunError::StateRemove { path, source } => {
            let line = format!(
                "{}: {source}; {branch} was moved but the join state was not removed; check that folder and its \
                 permissions, then run `ccwuji resolve` again to finish",
                path.display()
            );
            Report { lines: with_moved_first(moved, vec![line]), ..report }
        }
        _ => report,
    }
}
