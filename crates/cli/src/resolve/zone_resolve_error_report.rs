//! zone_resolve_error_report: the answer of a resolve in a zone folder that land's resolve_zone_replay refused
//! (SPEC-cli 03, "In a zone folder").

use std::path::PathBuf;

use ::join::JoinRunError;
use gitio::{TreeWithPathsAnswerError, TreeWithPathsRefusal};
use land::ZoneResolveError;

use super::resolve_refusal_report;
use crate::report::{failure_report, ExitCode, Report};

const VERB: &str = "resolve";

/// Every answer but NothingToResolve is owned by the zone's coordinator. StateStale and NotOurs are exit 3
/// "refused", land's text, the state file kept: next `remove <state> by hand, then ccwuji after-publish --move
/// <zone>`, and `mend that file by hand, then ccwuji resolve; or remove it, then ccwuji after-publish --move <zone>`.
/// NothingToResolve is exit 0 "nothing-to-resolve", next `ccwuji status`. StillMarked, Join, Files, Tree, Git and
/// Op answer as a request's resolve answers what each wraps (resolve_refusal_report over the JoinRunError a
/// request's resolve gives for it: StillMarked, Replay, the error itself, join's tree refusal over `files`, the
/// paused replay's conflicted paths, then Git and OpFailed). Oplog, Write and Unencodable are failure_report with
/// land's text.
pub fn zone_resolve_error_report(error: ZoneResolveError, zone: &str, files: &[PathBuf]) -> Report {
    let text = error.to_string();
    let refused = |next: String| Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![text.clone()],
        owner: None,
        next,
        fields: Vec::new(),
    };
    let report = match error {
        ZoneResolveError::StateStale { state, .. } => {
            refused(format!("remove {} by hand, then ccwuji after-publish --move {zone}", state.display()))
        }
        ZoneResolveError::NotOurs { .. } => refused(format!(
            "mend that file by hand, then ccwuji resolve; or remove it, then ccwuji after-publish --move {zone}"
        )),
        ZoneResolveError::NothingToResolve { .. } => {
            return Report {
                verb: VERB.to_string(),
                exit: ExitCode::Done,
                outcome: "nothing-to-resolve".to_string(),
                lines: vec!["no zone replay is paused in this folder; nothing to resolve".to_string()],
                owner: None,
                next: "ccwuji status".to_string(),
                fields: Vec::new(),
            };
        }
        ZoneResolveError::Oplog(_) | ZoneResolveError::Write(_) | ZoneResolveError::Unencodable { .. } => {
            failure_report(VERB, &text)
        }
        ZoneResolveError::StillMarked { files: marked } => {
            resolve_refusal_report(&JoinRunError::StillMarked(marked), None)
        }
        ZoneResolveError::Join(error) => resolve_refusal_report(&JoinRunError::Replay(error), None),
        ZoneResolveError::Files(error) => resolve_refusal_report(&error, None),
        ZoneResolveError::Tree(error) => resolve_refusal_report(&tree_refusal(error, files), None),
        ZoneResolveError::Git(error) => resolve_refusal_report(&JoinRunError::Git(error), None),
        ZoneResolveError::Op(record) => resolve_refusal_report(&JoinRunError::OpFailed(record), None),
    };
    Report { owner: Some("the zone's coordinator".to_string()), ..report }
}

/// join's rule for a failed build of the resolved tree over the conflicted `files` (join's tree_refusal, private to
/// join): a folder where a file entry is needed is ConflictedPathIsFolder; an Overlap is ConflictedPathRefused naming
/// the first of `files` that is its folder or its inner path, or no path when neither is there; NotAsStored and
/// Unusable are ConflictedPathRefused naming their path; each of those keeps the refusal's text as its reason. An
/// unreadable answer is ConflictedPathRefused naming no path, its message the reason; a git failure is Git.
fn tree_refusal(error: TreeWithPathsAnswerError, files: &[PathBuf]) -> JoinRunError {
    let refusal = match error {
        TreeWithPathsAnswerError::Unreadable { message } => {
            return JoinRunError::ConflictedPathRefused { path: None, reason: message };
        }
        TreeWithPathsAnswerError::Git(error) => return JoinRunError::Git(error),
        TreeWithPathsAnswerError::Refused(refusal) => refusal,
    };
    let path = match &refusal {
        TreeWithPathsRefusal::FolderInFrom { path } | TreeWithPathsRefusal::FolderInBase { path } => {
            return JoinRunError::ConflictedPathIsFolder { path: path.clone() };
        }
        TreeWithPathsRefusal::Overlap { folder, inner } => {
            files.iter().find(|file| *file == folder || *file == inner).cloned()
        }
        TreeWithPathsRefusal::NotAsStored { path } | TreeWithPathsRefusal::Unusable { path } => Some(path.clone()),
    };
    JoinRunError::ConflictedPathRefused { path, reason: refusal.to_string() }
}
