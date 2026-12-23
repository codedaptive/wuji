use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::Oid;

use super::{apply_drop, gone_snapshot_differs, kept_refs, locate_folder, partner_holders, DropRefs, Dropped, KeepFacts};
use crate::make::{not_a_folder, FolderError, LockWait};
use crate::plan::snap_ref;
use crate::record::{FolderKind, FolderRecord};
use crate::remove::{attempts_refusal, folder_state, head_refusal, step_check, unsaved_refusal, JoinReads, Joined};
use crate::teardown::{FolderLocks, name_set_aside, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub fn drop_request_set_aside<G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    saved: bool,
    refused: &[PathBuf],
    cap: Option<u64>,
    receipts: &dyn Fn(&Path) -> bool,
    actor: &str,
    wait: LockWait<'_>,
) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    let (worktree, gone) = locate_folder(git, fs, folder)?;
    let present = gone.is_none();
    let Some(admin_dir) = worktree.admin_dir.clone() else {
        return Err(not_a_folder(folder, "git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let (head, tip, record) = folder_state(git, fs, folder, &worktree, &admin_dir, !present)?;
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
    let snap_tip = git.read_ref(&snap_name).map_err(FolderError::Git)?;
    if present && !saved && snap_tip.is_none() {
        return Err(FolderError::NotRemovedUnsaved {
            path: folder.to_path_buf(),
            refused: refused.to_vec(),
            cap,
        });
    }
    let holders = partner_holders(git, fs, &record.zone, &request)?;
    if !holders.is_empty() {
        return Ok((Dropped::PartnerOf { folders: holders }, Vec::new()));
    }
    let differs = gone_snapshot_differs(git, !present, snap_tip.as_ref(), &tip)?;
    let op_id = log.new_op_id();
    let kept = kept_refs(
        &record.zone, &request, &op_id,
        KeepFacts { joined, present, saved, snap_differs: differs },
        &tip, snap_tip.as_ref(),
    ).map_err(FolderError::Plan)?;
    let teardowns = name_set_aside(log, vec![Teardown {
        path: worktree.path,
        admin_dir,
        gone,
        set_aside: None,
    }]);
    let snap = snap_tip.as_ref().map(|oid| (snap_name.as_str(), oid));
    let aside = apply_drop(
        git, log, fs, folder, op_id, DropRefs { branch: &head, tip: &tip, snap, kept: &kept }, actor, &teardowns,
        FolderLocks { wait },
    )?;
    if kept.is_empty() {
        return Ok((Dropped::Nothing, aside));
    }
    let named = |leaf: &str| kept.iter().map(|(name, _)| name).find(|name| name.ends_with(leaf)).cloned();
    Ok((Dropped::Kept { branch: named("/branch"), snapshot: named("/snapshot") }, aside))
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
