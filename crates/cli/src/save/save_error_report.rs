use wuji_types::{OpRecord, OpResult, OplogError, SnapshotError, WUJI_CHANGE_ID_KEY};

use verbs::lock::lock_report;
use verbs::report::{failure_report, head_refusal, repeat_head_refusal, ExitCode, Holder, Report};

const NEXT_SENTENCE: &str = "ccwuji save \"<one line saying what changed>\"";

pub fn save_error_report(error: &SnapshotError, holder: Holder) -> Report {
    match error {
        SnapshotError::BadSentence { reason } => {
            refused(vec![reason.clone(), "nothing ran".to_string()], None, NEXT_SENTENCE)
        }
        SnapshotError::UnbornHead { .. } | SnapshotError::DetachedHead { .. } => {
            let lines = vec![error.to_string(), "no save commit was written".to_string()];
            match holder {
                Holder::Request => {
                    let next = format!("check out {} in this folder, then ccwuji save again", holder.branch());
                    head_refusal("save", lines, &next)
                }
                Holder::Checkout => repeat_head_refusal("save", lines, holder),
            }
        }
        SnapshotError::ChangeIdMissing { head } => refused(
            vec![
                format!("HEAD {head} is {}'s but carries no {WUJI_CHANGE_ID_KEY}", holder.owner()),
                "no save commit was written; the snapshot ref may have moved".to_string(),
            ],
            Some(format!("the commit {head}")),
            &format!("ask {} to mend HEAD's trailers", holder.overseer()),
        ),
        SnapshotError::PathNotUtf8 { path } => refused(
            vec![format!(
                "the refused file {path:?} has a name that is not UTF-8, so it cannot be passed to git; this \
                 snapshot wrote no commit"
            )],
            Some(format!("the file {}", path.display())),
            "rename the file to a UTF-8 name, then ccwuji save again",
        ),
        SnapshotError::BranchMoved(record) => busy(vec![
            moved_line("the branch", record),
            "this save did not move the branch; the snapshot ref may have moved".to_string(),
        ]),
        SnapshotError::RefMoved(record) => {
            busy(vec![format!("{}; this snapshot moved nothing", moved_line("the snapshot ref", record))])
        }
        SnapshotError::OpRepeated(_) => Report {
            verb: "save".to_string(),
            exit: ExitCode::Done,
            outcome: "already-done".to_string(),
            lines: vec!["this save was already done".to_string()],
            owner: None,
            next: "ccwuji join".to_string(),
            fields: Vec::new(),
        },
        SnapshotError::IndexNotSet { commit, error } => Report {
            lines: vec![
                format!("the folder's index could not be set to commit {commit}'s tree: {error}"),
                format!("the branch stands at commit {commit}; the snapshot ref may have moved"),
                "the index step left the files untouched; the index is the old one, or the saved tree without its \
                 skip-worktree bits if the sparse-checkout reapply failed; a repeat sets it"
                    .to_string(),
            ],
            ..failure_report("save", "")
        },
        SnapshotError::CapMismatch { paths } => failure_report("save", &format!(
            "the capped tree did not differ from the full tree by the refused files only: {}; git read an exclude \
             differently than intended, or the folder changed while save ran",
            paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", ")
        )),
        SnapshotError::FileSize { path, error } => {
            failure_report("save", &format!("the size of {} could not be read: {error}", path.display()))
        }
        SnapshotError::BadTarget { reason } => {
            failure_report("save", &format!("the snapshot ref cannot be named: {reason}"))
        }
        SnapshotError::Git(error) => verbs::report::commit_signing_report("save", error, None)
            .unwrap_or_else(|| failure_report("save", &error.to_string())),
        SnapshotError::Oplog(OplogError::Lock(lock)) => lock_report("save", lock),
        SnapshotError::Oplog(error) => failure_report("save", &error.to_string()),
        SnapshotError::Trailers(error) => failure_report("save", &error.to_string()),
        SnapshotError::ChangeId(error) => failure_report("save", &error.to_string()),
    }
}

fn refused(lines: Vec<String>, owner: Option<String>, next: &str) -> Report {
    Report {
        verb: "save".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner,
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn busy(lines: Vec<String>) -> Report {
    Report {
        verb: "save".to_string(),
        exit: ExitCode::Busy,
        outcome: "busy".to_string(),
        lines,
        owner: None,
        next: "repeat the same command later".to_string(),
        fields: Vec::new(),
    }
}

fn moved_line(what: &str, record: &OpRecord) -> String {
    match &record.result {
        Some(OpResult::Stale { refname, .. }) => format!("{what} {refname} moved while save ran"),
        Some(OpResult::Moved) | Some(OpResult::NotMoved { .. }) | Some(OpResult::StepRefused { .. }) | None => {
            format!("{what} moved while save ran")
        }
    }
}
