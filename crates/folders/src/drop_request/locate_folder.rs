use std::path::Path;

use gitio::{Git, Worktree};

use crate::make::FolderError;
use crate::presence::{folder_presence, GoneEvidence, Presence};
use crate::remove::listed_worktree;

pub(crate) fn locate_folder(git: &Git, folder: &Path) -> Result<(Worktree, Option<GoneEvidence>), FolderError> {
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let worktree = listed_worktree(&worktrees, folder).ok_or_else(|| not_a_folder(folder, "git lists no worktree there"))?;
    let presence = folder_presence(git, &worktree).map_err(|e| match e {
        FolderError::NotAFolder { reason, .. } => not_a_folder(folder, &reason),
        other => other,
    })?;
    match presence {
        Presence::Present => Ok((worktree, None)),
        Presence::Gone { evidence } => Ok((worktree, Some(evidence))),
        Presence::Unreachable { why } => Err(FolderError::FolderUnreachable {
            path: folder.to_path_buf(),
            why,
        }),
    }
}

fn not_a_folder(folder: &Path, reason: &str) -> FolderError {
    FolderError::NotAFolder {
        path: folder.to_path_buf(),
        reason: reason.to_string(),
    }
}
