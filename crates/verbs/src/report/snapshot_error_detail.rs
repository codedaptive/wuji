use wuji_types::SnapshotError;
use wuji_types::{OpRecord, OpResult, WUJI_CHANGE_ID_KEY};

pub fn snapshot_error_detail(error: &SnapshotError) -> String {
    match error {
        SnapshotError::Git(inner) => inner.to_string(),
        SnapshotError::Oplog(inner) => inner.to_string(),
        SnapshotError::Trailers(inner) => inner.to_string(),
        SnapshotError::ChangeId(inner) => inner.to_string(),
        SnapshotError::ChangeIdMissing { head } => {
            format!("HEAD {head} is this request's and zone's but carries no {WUJI_CHANGE_ID_KEY}")
        }
        SnapshotError::RefMoved(record) => {
            format!("the snapshot ref {}; this snapshot moved nothing", stale_text(record))
        }
        SnapshotError::OpRepeated(record) => format!(
            "the op log already holds a done record for key {} (op {}); this attempt moved nothing",
            record.key, record.op_id
        ),
        SnapshotError::FileSize { path, error } => format!(
            "the size of {} could not be read: {error}; {NO_SNAPSHOT_COMMIT}",
            path.display()
        ),
        SnapshotError::PathNotUtf8 { path } => format!(
            "the refused file {path:?} has a name that is not UTF-8, so it cannot be passed to git as an exclude; \
             {NO_SNAPSHOT_COMMIT}"
        ),
        SnapshotError::CapMismatch { paths } => format!(
            "the capped tree did not differ from the full tree by exactly the refused files: {}; {NO_SNAPSHOT_COMMIT}",
            paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>().join(", ")
        ),
        SnapshotError::BranchMoved(record) => format!("the branch {}", stale_text(record)),
        SnapshotError::IndexNotSet { commit, error } => format!(
            "the folder's index could not be set to commit {commit}'s tree: {error}; the index step left the files \
             untouched, and the index is the old one, or that tree without its skip-worktree bits if the \
             sparse-checkout reapply failed"
        ),
        SnapshotError::UnbornHead { .. }
        | SnapshotError::DetachedHead { .. }
        | SnapshotError::BadTarget { .. }
        | SnapshotError::BadSentence { .. } => error.to_string(),
    }
}

const NO_SNAPSHOT_COMMIT: &str = "this snapshot wrote no commit";

fn stale_text(record: &OpRecord) -> String {
    match &record.result {
        Some(OpResult::Stale { refname, actual }) => {
            let held = actual.as_ref().map_or_else(|| "absent".to_string(), ToString::to_string);
            format!("{refname} was not at the value read (it holds {held})")
        }
        Some(OpResult::StepRefused { why }) => format!("did not move, refused by its step: {why}"),
        Some(OpResult::Moved) | Some(OpResult::NotMoved { .. }) | None => {
            format!("was not at the value read (op {})", record.op_id)
        }
    }
}
