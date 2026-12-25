use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::{FolderError, Oid, Worktree};

use crate::make::not_a_folder;

pub(crate) fn folder_head<G: GitFolder + ?Sized>(
    git: &G,
    folder: &Path,
    worktree: &Worktree,
    gone: bool,
) -> Result<(String, Oid), FolderError> {
    let (head, tip) = if gone {
        (worktree.branch.clone(), worktree.head.clone())
    } else {
        git.head(folder).map_err(FolderError::Git)?
    };
    let head = head.ok_or_else(|| not_a_folder(folder, "its HEAD names no branch"))?;
    let tip = tip.ok_or_else(|| not_a_folder(folder, "its branch has no commit"))?;
    Ok((head, tip))
}
