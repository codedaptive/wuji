use std::path::Path;

use wuji_types::{FolderError, JoinError, JoinRunError, Oid, OplogError};

use super::absorb_report::SAVE_NEXT;
use crate::join::{join_run_git_error, join_signing_report};
use crate::upkeep::folders_error_report;
use verbs::context::branch_short_name;
use verbs::lock::lock_report;
use verbs::report::{failure_report, git_folder_gone, with_moved_first, ExitCode, Holder, Report};

pub(crate) fn absorb_join_refusal(
    error: &JoinRunError,
    moved: Option<&str>,
    holder: Holder,
    own: Option<&Path>,
) -> Report {
    let gone = own
        .zip(join_run_git_error(error))
        .and_then(|(own, git)| git_folder_gone("absorb", git, own, with_moved_first(moved, Vec::new())));
    if let Some(report) = gone {
        return report;
    }
    if let Some(report) = join_signing_report("absorb", error, moved) {
        return report;
    }
    let report = refusal(error, holder);
    Report { lines: with_moved_first(moved, report.lines), ..report }
}

fn refusal(error: &JoinRunError, holder: Holder) -> Report {
    const COORDINATOR: (&str, &str) = ("the zone coordinator", "ask the zone coordinator");
    let own = holder.owner();
    match (error, holder) {
        (JoinRunError::ZoneMissing(zone), Holder::Request) => {
            refused(&format!("zone ref {zone} does not exist"), COORDINATOR)
        }
        (JoinRunError::ZoneMissing(parent), Holder::Checkout) => {
            let parent = branch_short_name(parent).to_string();
            folders_error_report("absorb", &FolderError::ParentMissing { parent })
        }
        (JoinRunError::RequestMissing(request), Holder::Request) => {
            refused(&format!("request ref {request} does not exist"), (own, SAVE_NEXT))
        }
        (JoinRunError::RequestMissing(branch), Holder::Checkout) => refused(
            &format!("the branch {} does not exist", branch_short_name(branch)),
            (own, holder.not_a_folder_next()),
        ),
        (JoinRunError::Oplog(OplogError::Protected { refname, by, .. }), Holder::Request) => {
            refused(&format!("{refname} is protected by {by}"), COORDINATOR)
        }
        (JoinRunError::Oplog(OplogError::Protected { refname, by, .. }), Holder::Checkout) => {
            let short = branch_short_name(refname);
            refused(
                &format!("{short} is protected by {by}"),
                (
                    &format!("whoever moved {short}"),
                    &format!("read what moved it with ccwuji log --ref {refname}, then ccwuji absorb"),
                ),
            )
        }
        (JoinRunError::Oplog(OplogError::Lock(lock)), _) => lock_report("absorb", lock),
        _ => match commit_fault(error) {
            Some((id, fault)) => refused(&format!("commit {} of {own} has {fault}", id.short_id()), (own, SAVE_NEXT)),
            None => failure_report("absorb", &error.to_string()),
        },
    }
}

fn commit_fault(error: &JoinRunError) -> Option<(&Oid, &'static str)> {
    match error {
        JoinRunError::Replay(JoinError::MergeCommit(id)) => Some((id, "more than one parent")),
        JoinRunError::Replay(JoinError::RootCommit(id)) => Some((id, "no parent")),
        JoinRunError::Replay(JoinError::EmptyAuthorDate(id)) => Some((id, "an empty author date")),
        _ => None,
    }
}

fn refused(what: &str, (owner, next): (&str, &str)) -> Report {
    Report {
        verb: "absorb".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("{what}, so absorb rewrites nothing; nothing moved")],
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}
