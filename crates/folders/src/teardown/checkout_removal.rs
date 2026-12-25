use std::path::Path;

use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{CheckoutRecord, FolderError, Oid, Worktree};

use super::{checkout_snap_name, folder_head, FolderRemoval};
use crate::drop_request::gone_snapshot_differs;
use crate::make::not_a_folder;
use crate::remove::{recorded_removed, unsaved_refusal, SavedState};

pub(crate) fn checkout_removal<G: GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps + ?Sized>(
    git: &G,
    log: &L,
    folder: &Path,
    worktree: &Worktree,
    gone: bool,
    record: &CheckoutRecord,
    state: &SavedState<'_>,
) -> Result<FolderRemoval, FolderError> {
    let (head, tip) = folder_head(git, folder, worktree, gone)?;
    if head != record.branch {
        return Err(not_a_folder(
            folder,
            &format!("its HEAD is on {head}, not its checkout branch {}", record.branch),
        ));
    }
    if !gone {
        if let Some(refusal) = unsaved_refusal(folder, state.saved, state.refused, state.cap) {
            return Err(refusal);
        }
    }
    let snap_name = checkout_snap_name(record)?;
    let snap_tip = git.read_ref(&snap_name).map_err(FolderError::Git)?;
    if gone_snapshot_differs(git, gone, snap_tip.as_ref(), &tip)? {
        return Err(FolderError::NotRemovedUnsaved { path: folder.to_path_buf(), refused: vec![], cap: None });
    }
    if recorded_removed(git, log, &head, &tip)?.is_none() {
        check_in_parent(git, folder, record, &tip)?;
    }
    Ok(FolderRemoval { branch: head, tip, snap: snap_tip.map(|oid| (snap_name, oid)), keep: None })
}

fn check_in_parent<G: GitRefs + GitHistory + ?Sized>(
    git: &G,
    folder: &Path,
    record: &CheckoutRecord,
    tip: &Oid,
) -> Result<(), FolderError> {
    let parent = git
        .read_ref(&record.parent)
        .map_err(FolderError::Git)?
        .ok_or_else(|| FolderError::ParentMissing { parent: record.parent.clone() })?;
    if git.is_ancestor(tip, &parent).map_err(FolderError::Git)? {
        return Ok(());
    }
    Err(FolderError::NotJoined {
        path: folder.to_path_buf(),
        branch: record.branch.clone(),
        zone_branch: record.parent.clone(),
    })
}
