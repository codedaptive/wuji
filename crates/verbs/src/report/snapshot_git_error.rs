use wuji_types::{GitError, SnapshotError, WujiTrailerError};

pub fn snapshot_git_error(error: &SnapshotError) -> Option<&GitError> {
    match error {
        SnapshotError::Git(git)
        | SnapshotError::Trailers(WujiTrailerError::Git(git))
        | SnapshotError::IndexNotSet { error: git, .. } => Some(git),
        _ => None,
    }
}
