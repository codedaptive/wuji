use std::path::Path;

use wuji_api::{FileSystem, GitFolder};
use wuji_types::Worktree;

use crate::make::{not_a_folder, FolderError};
use crate::presence::{folder_presence, GoneEvidence, Presence};
use crate::remove::listed_worktree;

pub(crate) fn locate_folder<G: GitFolder + ?Sized>(git: &G, fs: &dyn FileSystem, folder: &Path) -> Result<(Worktree, Option<GoneEvidence>), FolderError> {
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let worktree = listed_worktree(fs, &worktrees, folder).ok_or_else(|| not_a_folder(folder, "git lists no worktree there"))?;
    let presence = folder_presence(git, fs, &worktree).map_err(|e| match e {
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
