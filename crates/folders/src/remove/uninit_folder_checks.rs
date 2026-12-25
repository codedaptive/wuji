use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};
use wuji_types::{FolderError, FolderKind, FolderLeft, FolderRecord, ListedRecord, Oid, Presence, TRYSNAP_REF_PREFIX, snap_ref};

use super::listed_wuji_folders;
use crate::drop_request::gone_snapshot_differs;
use crate::presence::folder_presence;
use crate::teardown::checkout_snap_name;

pub fn uninit_folder_checks<G: GitRefs + GitFolder + GitObjects + ?Sized>(git: &G, fs: &dyn FileSystem) -> Result<Vec<FolderLeft>, FolderError> {
    let mut left = Vec::new();
    for (worktree, record) in listed_wuji_folders(git, fs)? {
        match folder_presence(fs, &worktree)? {
            Presence::Present => {}
            Presence::Unreachable { why } => left.push(FolderLeft::Unreachable { path: worktree.path, why }),
            Presence::Gone { .. } => {
                let read = match record {
                    ListedRecord::Folder(folder) => folder_snap_name(&folder)?.map(|name| (name, worktree.head)),
                    ListedRecord::Checkout(checkout) => {
                        let tip = git.read_ref(&checkout.branch).map_err(FolderError::Git)?;
                        Some((checkout_snap_name(&checkout)?, tip))
                    }
                };
                if let Some((snapshot_ref, tip)) = read {
                    left.extend(gone_snapshot(git, worktree.path, snapshot_ref, tip)?);
                }
            }
        }
    }
    Ok(left)
}

fn folder_snap_name(record: &FolderRecord) -> Result<Option<String>, FolderError> {
    Ok(match (record.kind, &record.request) {
        (FolderKind::Request, Some(request)) => Some(snap_ref(&record.zone, request).map_err(FolderError::Plan)?),
        (FolderKind::Attempt(k), Some(request)) => Some(format!("{TRYSNAP_REF_PREFIX}{}/{request}/{k}", record.zone)),
        _ => None,
    })
}

fn gone_snapshot<G: GitRefs + GitObjects + ?Sized>(
    git: &G,
    path: PathBuf,
    snapshot_ref: String,
    tip: Option<Oid>,
) -> Result<Option<FolderLeft>, FolderError> {
    let Some(snapshot) = git.read_ref(&snapshot_ref).map_err(FolderError::Git)? else {
        return Ok(None);
    };
    let held = match tip.filter(|tip| !tip.is_zero()) {
        None => true,
        Some(tip) => gone_snapshot_differs(git, true, Some(&snapshot), &tip)?,
    };
    Ok(held.then_some(FolderLeft::GoneSnapshot { path, snapshot_ref, snapshot }))
}
