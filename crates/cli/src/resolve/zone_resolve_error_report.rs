use std::path::{Path, PathBuf};

use wuji_types::{tree_refusal, JoinError, JoinRunError, TreeWithPathsAnswerError, ZoneResolveError};

use super::{resolve_refusal_report, with_fresh_replay};
use crate::join::join_run_git_error;
use verbs::report::{commit_signing_report, failure_report, next_word, own_git_folder_gone, ExitCode, Holder, Report};

const VERB: &str = "resolve";
const RESOLVE: &str = "ccwuji resolve --actor <name>";

pub fn zone_resolve_error_report(
    error: ZoneResolveError,
    zone: &str,
    files: &[PathBuf],
    resolved: &[PathBuf],
    state: &Path,
    own: Option<&Path>,
) -> Report {
    let git = match &error {
        ZoneResolveError::Git(git)
        | ZoneResolveError::Join(JoinError::Git(git))
        | ZoneResolveError::Tree(TreeWithPathsAnswerError::Git(git)) => Some(git),
        ZoneResolveError::Files(error) => join_run_git_error(error),
        _ => None,
    };
    let answered = own_git_folder_gone(VERB, own, git, Vec::new())
        .or_else(|| git.and_then(|git| commit_signing_report(VERB, git, None)));
    if let Some(report) = answered {
        return report;
    }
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
    let zone = next_word(zone);
    let report = match error {
        ZoneResolveError::StateStale { state, .. } => {
            refused(format!("remove {} by hand, then ccwuji after-publish --move {zone} --actor <name>", state.display()))
        }
        ZoneResolveError::NotOurs { .. } => refused(format!(
            "mend that file by hand, then ccwuji resolve --actor <name>; or remove it, then ccwuji after-publish \
             --move {zone} --actor <name>"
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
            resolve_refusal_report(&JoinRunError::StillMarked(marked), None, RESOLVE, Holder::Request, None)
        }
        ZoneResolveError::Join(error) => join_arm_report(error, &zone, files, resolved, state),
        ZoneResolveError::Files(error) => resolve_refusal_report(&error, None, RESOLVE, Holder::Request, None),
        ZoneResolveError::Tree(error) => resolve_refusal_report(&tree_refusal(error, files), None, RESOLVE, Holder::Request, None),
        ZoneResolveError::Git(error) => resolve_refusal_report(&JoinRunError::Git(error), None, RESOLVE, Holder::Request, None),
        ZoneResolveError::Op(record) => resolve_refusal_report(&JoinRunError::OpFailed(record), None, RESOLVE, Holder::Request, None),
    };
    Report { owner: Some("the zone's coordinator".to_string()), ..report }
}

fn join_arm_report(error: JoinError, zone: &str, files: &[PathBuf], resolved: &[PathBuf], state: &Path) -> Report {
    let error = JoinRunError::Replay(error);
    let report = resolve_refusal_report(&error, None, RESOLVE, Holder::Request, None);
    let JoinRunError::Replay(JoinError::PausedOffLine { tip, .. }) = &error else {
        return report;
    };
    let then = format!("ccwuji after-publish --move {zone}");
    with_fresh_replay(report, tip, &[files, resolved].concat(), state, &then)
}
