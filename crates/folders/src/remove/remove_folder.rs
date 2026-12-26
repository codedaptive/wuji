use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};

use super::attempts_refusal::attempts_refusal;
use super::delete_folder_refs::delete_folder_refs;
use super::folder_state::folder_state;
use super::step_check::step_check;
use super::unsaved_refusal::unsaved_refusal;
use super::{head_refusal, recorded_removed, FolderRefs, JoinReads, Joined, SavedState};
use wuji_types::{ContentOn, FolderError, FolderKind, Removed, SetAside, snap_ref, Worktree};
use crate::drop_request::{gone_snapshot_differs, locate_folder};
use crate::make::{not_a_folder, read_checkout_record};
use crate::plan::KeptOwner;
use crate::teardown::{checkout_removal, FolderLocks, FolderRemoval, name_set_aside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn remove_folder<G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    state: SavedState<'_>,
    receipts: &dyn Fn(&Path) -> bool,
    origin: Option<&str>,
    actor: &str,
    locks: FolderLocks<'_>,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    let (worktree, gone) = locate_folder(git, fs, folder)?;
    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(not_a_folder(folder, "git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let FolderRemoval { branch, tip, snap, keep } = match read_checkout_record(fs, &admin_dir)? {
        Some(record) => checkout_removal(git, log, folder, &worktree, gone.is_some(), &record, &state)?,
        None => request_removal(
            git, log, fs, folder, &worktree, &admin_dir, gone.is_some(), &state, receipts, origin,
        )?,
    };
    let teardowns = name_set_aside(log, vec![Teardown {
        path: worktree.path,
        admin_dir,
        gone: gone.clone(),
        set_aside: None,
    }]);
    let snap = snap.as_ref().map(|(name, oid)| (name.as_str(), oid));
    let keep = keep.as_ref().map(|(owner, on)| (owner, *on));
    let (aside, kept) = delete_folder_refs(
        git,
        log,
        fs,
        folder,
        FolderRefs { branch: &branch, tip: &tip, snap, keep },
        actor,
        &teardowns,
        locks.wait,
    )?;
    match gone {
        Some(evidence) => Ok((Removed::Gone { evidence, kept }, aside)),
        None => Ok((Removed::Present { kept }, aside)),
    }
}

#[allow(clippy::too_many_arguments)]
fn request_removal<G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    worktree: &Worktree,
    admin_dir: &Path,
    gone: bool,
    state: &SavedState<'_>,
    receipts: &dyn Fn(&Path) -> bool,
    origin: Option<&str>,
) -> Result<FolderRemoval, FolderError> {
    let (head, tip, record) = folder_state(git, fs, folder, worktree, admin_dir, gone)?;
    let (request, snap) = match (record.kind, &record.request) {
        (FolderKind::Attempt(k), _) => {
            return Err(FolderError::AttemptFolder {
                path: folder.to_path_buf(),
                k,
            })
        }
        (FolderKind::Zone, _) => (String::new(), None),
        (FolderKind::Request, Some(request)) => {
            let snap_name = snap_ref(&record.zone, request).map_err(FolderError::Plan)?;
            let snap_tip = git.read_ref(&snap_name).map_err(FolderError::Git)?;
            (request.clone(), snap_tip.map(|oid| (snap_name, oid)))
        }
        (FolderKind::Request, None) => return Err(not_a_folder(folder, "its record names no request")),
    };
    head_refusal(folder, &record, &request, &head)?;
    if !gone {
        if let Some(err) = unsaved_refusal(folder, state.saved, state.refused, state.cap) {
            return Err(err);
        }
    }
    if gone_snapshot_differs(git, gone, snap.as_ref().map(|(_, oid)| oid), &tip)? {
        return Err(FolderError::NotRemovedUnsaved {
            path: folder.to_path_buf(),
            refused: vec![],
            cap: None,
        });
    }
    let on = match step_check(
        git,
        folder,
        &record,
        &request,
        &head,
        &tip,
        JoinReads {
            origin,
            recorded: &|| recorded_removed(git, log, &head, &tip),
            receipts,
        },
    )? {
        Joined::Recorded(on) => on,
        Joined::ByContent(on) => Some(on),
        Joined::Merged => Some(ContentOn::Zone),
        Joined::Contained => None,
    };
    attempts_refusal(git, folder, &record.zone, &request)?;
    let keep = on.map(|on| (KeptOwner::Request { zone: record.zone, request }, on));
    Ok(FolderRemoval { branch: head, tip, snap, keep })
}
