use std::path::{Path, PathBuf};

use wuji_api::{GitFolder, GitHistory, GitRefs};
use wuji_types::{CheckoutRecord, FolderError, Worktree};

use super::DropTarget;
use crate::plan::KeptOwner;
use crate::remove::unsaved_refusal;
use crate::teardown::{checkout_head, checkout_parent_tip, checkout_snap_name};

pub(crate) fn checkout_drop_target<G: GitRefs + GitHistory + GitFolder + ?Sized>(
    git: &G,
    folder: &Path,
    worktree: &Worktree,
    present: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    record: &CheckoutRecord,
) -> Result<DropTarget, FolderError> {
    let (head, tip) = checkout_head(git, folder, worktree, !present, record)?;
    if present {
        if let Some(err) = unsaved_refusal(folder, true, refused, cap) {
            return Err(err);
        }
    }
    let joined = git.is_ancestor(&tip, &checkout_parent_tip(git, record)?).map_err(FolderError::Git)?;
    let snap_name = checkout_snap_name(record)?;
    Ok(DropTarget { head, tip, joined, snap_name, owner: KeptOwner::Checkout { branch: record.branch.clone() } })
}
