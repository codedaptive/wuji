use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};
use wuji_types::Worktree;

use super::listed_wuji_folders::listed_wuji_folders;
use super::FolderLeft;
use crate::drop_request::gone_snapshot_differs;
use crate::make::FolderError;
use crate::plan::{snap_ref, TRYSNAP_REF_PREFIX};
use crate::presence::{folder_presence, Presence};
use crate::record::{FolderKind, FolderRecord};

pub fn uninit_folder_checks<G: GitRefs + GitFolder + GitObjects + ?Sized>(git: &G, fs: &dyn FileSystem) -> Result<Vec<FolderLeft>, FolderError> {
    let mut left = Vec::new();
    for (worktree, record) in listed_wuji_folders(git, fs)? {
        match folder_presence(git, fs, &worktree)? {
            Presence::Present => {}
            Presence::Unreachable { why } => left.push(FolderLeft::Unreachable { path: worktree.path, why }),
            Presence::Gone { .. } => left.extend(gone_snapshot(git, worktree, &record)?),
        }
    }
    Ok(left)
}

fn gone_snapshot<G: GitRefs + GitObjects + ?Sized>(git: &G, worktree: Worktree, record: &FolderRecord) -> Result<Option<FolderLeft>, FolderError> {
    let snapshot_ref = match (record.kind, &record.request) {
        (FolderKind::Request, Some(request)) => snap_ref(&record.zone, request).map_err(FolderError::Plan)?,
        (FolderKind::Attempt(k), Some(request)) => format!("{TRYSNAP_REF_PREFIX}{}/{request}/{k}", record.zone),
        _ => return Ok(None),
    };
    let Some(snapshot) = git.read_ref(&snapshot_ref).map_err(FolderError::Git)? else {
        return Ok(None);
    };
    let tip = worktree.head.as_ref().filter(|head| !head.is_zero());
    let held = match tip {
        None => true,
        Some(tip) => gone_snapshot_differs(git, true, Some(&snapshot), tip)?,
    };
    Ok(held.then_some(FolderLeft::GoneSnapshot {
        path: worktree.path,
        snapshot_ref,
        snapshot,
    }))
}
