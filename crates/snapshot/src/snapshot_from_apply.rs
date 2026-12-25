use wuji_types::{FormatterRun, RefusedFile, SnapshotError, SnapshotOutcome};
use wuji_types::Oid;
use wuji_types::ApplyOutcome;

pub(crate) fn snapshot_from_apply(
    outcome: ApplyOutcome,
    commit: Oid,
    tree: Oid,
    refused: Vec<RefusedFile>,
    formatted: Option<FormatterRun>,
) -> Result<SnapshotOutcome, SnapshotError> {
    match outcome {
        ApplyOutcome::Done(_) => Ok(SnapshotOutcome { commit, tree, written: true, refused, formatted }),
        ApplyOutcome::Repeated(record) => Err(SnapshotError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(SnapshotError::RefMoved(record)),
    }
}
