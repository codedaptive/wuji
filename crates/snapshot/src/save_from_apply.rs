use wuji_types::SnapshotError;
use wuji_types::ApplyOutcome;

pub(crate) fn save_from_apply(outcome: ApplyOutcome) -> Result<(), SnapshotError> {
    match outcome {
        ApplyOutcome::Done(_) => Ok(()),
        ApplyOutcome::Repeated(record) => Err(SnapshotError::OpRepeated(record)),
        ApplyOutcome::Failed(record) => Err(SnapshotError::BranchMoved(record)),
    }
}
