use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo};
use wuji_types::{FolderError, FolderKind, FolderRecord, Oid, Worktree, snap_ref};

use super::DropTarget;
use crate::make::not_a_folder;
use crate::plan::KeptOwner;
use crate::remove::{attempts_refusal, folder_state, head_refusal, step_check, unsaved_refusal, JoinReads, Joined};

#[allow(clippy::too_many_arguments)]
pub(crate) fn request_drop_target<G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    worktree: &Worktree,
    admin_dir: &Path,
    present: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<DropTarget, FolderError> {
    let (head, tip, record) = folder_state(git, fs, folder, worktree, admin_dir, !present)?;
    let request = request_of(folder, &record)?;
    head_refusal(folder, &record, &request, &head)?;
    if present {
        if let Some(err) = unsaved_refusal(folder, true, refused, cap) {
            return Err(err);
        }
    }
    let joined = is_joined(git, folder, &record, &request, &head, &tip, receipts)?;
    attempts_refusal(git, folder, &record.zone, &request)?;
    let snap_name = snap_ref(&record.zone, &request).map_err(FolderError::Plan)?;
    Ok(DropTarget { head, tip, joined, snap_name, owner: KeptOwner::Request { zone: record.zone, request } })
}

fn request_of(folder: &Path, record: &FolderRecord) -> Result<String, FolderError> {
    match (record.kind, &record.request) {
        (FolderKind::Attempt(k), _) => Err(FolderError::AttemptFolder {
            path: folder.to_path_buf(),
            k,
        }),
        (FolderKind::Zone, _) => Ok(String::new()),
        (FolderKind::Request, Some(request)) => Ok(request.clone()),
        (FolderKind::Request, None) => Err(not_a_folder(folder, "its record names no request")),
    }
}

fn is_joined<G: GitRefs + GitHistory + GitObjects + ?Sized>(
    git: &G,
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
    tip: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<bool, FolderError> {
    match step_check(
        git, folder, record, request, head, tip, JoinReads { origin: None, recorded: &|| Ok(None), receipts },
    ) {
        Ok(Joined::Contained) => Ok(true),
        Ok(_) | Err(FolderError::NotJoined { .. }) => Ok(false),
        Err(other) => Err(other),
    }
}
