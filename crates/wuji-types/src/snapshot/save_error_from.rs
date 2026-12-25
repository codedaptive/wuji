use crate::{SaveError, SnapshotError};

impl From<SnapshotError> for SaveError {
    fn from(error: SnapshotError) -> Self {
        SaveError::Snapshot(error)
    }
}
