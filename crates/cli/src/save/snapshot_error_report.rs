use std::path::Path;

use wuji_types::{OpResult, OplogError, SnapshotError, WujiTrailerError, WUJI_CHANGE_ID_KEY};

use verbs::lock::lock_report;
use verbs::report::{
    commit_signing_report, failure_report, index_not_set_lines, own_git_folder_gone, repeat_head_refusal,
    snapshot_git_error, ExitCode, Holder, Report,
};

const VERB: &str = "snapshot";

pub fn snapshot_error_report(error: &SnapshotError, holder: Holder, own: Option<&Path>) -> Report {
    let gone = own_git_folder_gone(VERB, own, snapshot_git_error(error), index_not_set_lines(error));
    if let Some(report) = gone {
        return report;
    }
    match error {
        SnapshotError::UnbornHead { .. } | SnapshotError::DetachedHead { .. } => {
            repeat_head_refusal(VERB, vec![error.to_string(), "nothing was snapshotted".to_string()], holder)
        }
        SnapshotError::PathNotUtf8 { path } => refused(
            vec![format!(
                "the refused file {path:?} has a name that is not UTF-8, so it cannot be passed to git; nothing was \
                 snapshotted"
            )],
            format!("the file {}", path.display()),
            "rename the file to a UTF-8 name, then repeat the same command",
        ),
        SnapshotError::RefMoved(record) => {
            let line = match &record.result {
                Some(OpResult::Stale { refname, .. }) => {
                    format!("the snapshot ref {refname} moved while snapshot ran; nothing moved")
                }
                None
                | Some(OpResult::Moved)
                | Some(OpResult::NotMoved { .. })
                | Some(OpResult::StepRefused { .. }) => {
                    "the snapshot ref moved while snapshot ran; nothing moved".to_string()
                }
            };
            Report {
                verb: VERB.to_string(),
                exit: ExitCode::Busy,
                outcome: "busy".to_string(),
                lines: vec![line],
                owner: None,
                next: "repeat the same command later".to_string(),
                fields: Vec::new(),
            }
        }
        SnapshotError::OpRepeated(_) => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Done,
            outcome: "already-done".to_string(),
            lines: vec!["this snapshot was already done".to_string()],
            owner: None,
            next: "nothing to do".to_string(),
            fields: Vec::new(),
        },
        SnapshotError::BadTarget { reason } => {
            failure_report(VERB, &format!("the snapshot ref cannot be named: {reason}"))
        }
        SnapshotError::Git(git) => commit_signing_report(VERB, git, None)
            .unwrap_or_else(|| failure_report(VERB, &git.to_string())),
        SnapshotError::Oplog(OplogError::Lock(lock)) => lock_report(VERB, lock),
        SnapshotError::Oplog(OplogError::Git(git)) => {
            failure_report(VERB, &format!("git failed inside the op log: {git}"))
        }
        SnapshotError::Oplog(_) => failure_report(VERB, "the op log could not be read or written"),
        SnapshotError::FileSize { path, .. } => {
            failure_report(VERB, &format!("the size of {} could not be read", path.display()))
        }
        SnapshotError::CapMismatch { paths } => failure_report(VERB, &format!(
            "the capped tree did not differ from the full tree by the refused files only: {}; git read an exclude \
             differently than intended, or the folder changed while snapshot ran",
            paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", ")
        )),
        SnapshotError::IndexNotSet { commit, error } => {
            failure_report(VERB, &format!("commit {commit} was written but the folder's index was not set: {error}"))
        }
        SnapshotError::Trailers(WujiTrailerError::Git(git)) => {
            failure_report(VERB, &format!("HEAD's Wuji trailers could not be read: {git}"))
        }
        SnapshotError::Trailers(_) => failure_report(VERB, "HEAD's Wuji trailers could not be read"),
        SnapshotError::ChangeId(_) => failure_report(VERB, "a new change ID could not be drawn"),
        SnapshotError::BadSentence { reason } => failure_report(VERB, &format!("the sentence was refused: {reason}")),
        SnapshotError::ChangeIdMissing { head } => {
            failure_report(VERB, &format!("HEAD {head} carries no {WUJI_CHANGE_ID_KEY}"))
        }
        SnapshotError::BranchMoved(_) => failure_report(VERB, "the folder's branch moved while snapshot ran"),
    }
}

fn refused(lines: Vec<String>, owner: String, next: &str) -> Report {
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(owner),
        next: next.to_string(),
        fields: Vec::new(),
    }
}
