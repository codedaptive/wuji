use crate::{JoinRunError, TreeWithPathsAnswerError, TreeWithPathsRefusal};
use std::path::PathBuf;

pub fn tree_refusal(error: TreeWithPathsAnswerError, files: &[PathBuf]) -> JoinRunError {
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
