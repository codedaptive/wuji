use std::path::Path;

use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{CheckoutRecord, ContentOn, FolderError, Oid, Worktree};

use super::{checkout_head, checkout_parent_tip, checkout_snap_name, FolderRemoval};
use crate::drop_request::gone_snapshot_differs;
use crate::plan::KeptOwner;
use crate::remove::{joined_by_content, recorded_removed, unsaved_refusal, SavedState};

pub(crate) fn checkout_removal<G: GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps + ?Sized>(
    git: &G,
    log: &L,
    folder: &Path,
    worktree: &Worktree,
    gone: bool,
    record: &CheckoutRecord,
    state: &SavedState<'_>,
) -> Result<FolderRemoval, FolderError> {
    let (head, tip) = checkout_head(git, folder, worktree, gone, record)?;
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
    let on = match recorded_removed(git, log, &head, &tip)? {
        Some(on) => on,
        None => in_parent(git, folder, record, &tip)?,
    };
    let keep = on.map(|on| (KeptOwner::Checkout { branch: record.branch.clone() }, on));
    Ok(FolderRemoval { branch: head, tip, snap: snap_tip.map(|oid| (snap_name, oid)), keep })
}

fn in_parent<G: GitRefs + GitHistory + GitObjects + ?Sized>(
    git: &G,
    folder: &Path,
    record: &CheckoutRecord,
    tip: &Oid,
) -> Result<Option<ContentOn>, FolderError> {
    let parent = checkout_parent_tip(git, record)?;
    if git.is_ancestor(tip, &parent).map_err(FolderError::Git)? {
        return Ok(None);
    }
    if joined_by_content(git, &record.base, &parent, tip)? {
        return Ok(Some(ContentOn::Parent));
    }
    Err(FolderError::NotJoined {
        path: folder.to_path_buf(),
        branch: record.branch.clone(),
        zone_branch: record.parent.clone(),
    })
}
