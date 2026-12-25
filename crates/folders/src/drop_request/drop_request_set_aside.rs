use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{Dropped, FolderError, LockWait, SetAside};

use super::{
    apply_drop, checkout_drop_target, gone_snapshot_differs, kept_refs, locate_folder, partner_holders,
    request_drop_target, DropRefs, KeepFacts,
};
use crate::make::{not_a_folder, read_checkout_record};
use crate::plan::KeptOwner;
use crate::teardown::{FolderLocks, name_set_aside, Teardown};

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
    let target = match read_checkout_record(fs, &admin_dir)? {
        Some(record) => checkout_drop_target(git, folder, &worktree, present, refused, cap, &record)?,
        None => request_drop_target(git, fs, folder, &worktree, &admin_dir, present, refused, cap, receipts)?,
    };
    let snap_tip = git.read_ref(&target.snap_name).map_err(FolderError::Git)?;
    if present && !saved && snap_tip.is_none() {
        return Err(FolderError::NotRemovedUnsaved {
            path: folder.to_path_buf(),
            refused: refused.to_vec(),
            cap,
        });
    }
    if let KeptOwner::Request { zone, request } = &target.owner {
        let holders = partner_holders(git, fs, zone, request)?;
        if !holders.is_empty() {
            return Ok((Dropped::PartnerOf { folders: holders }, Vec::new()));
        }
    }
    let differs = gone_snapshot_differs(git, !present, snap_tip.as_ref(), &target.tip)?;
    let op_id = log.new_op_id();
    let kept = kept_refs(
        &target.owner, &op_id,
        KeepFacts { joined: target.joined, present, saved, snap_differs: differs },
        &target.tip, snap_tip.as_ref(),
    ).map_err(FolderError::Plan)?;
    let teardowns = name_set_aside(log, vec![Teardown {
        path: worktree.path,
        admin_dir,
        gone,
        set_aside: None,
    }]);
    let snap = snap_tip.as_ref().map(|oid| (target.snap_name.as_str(), oid));
    let aside = apply_drop(
        git, log, fs, folder, op_id,
        DropRefs { branch: &target.head, tip: &target.tip, snap, kept: &kept },
        actor, &teardowns, FolderLocks { wait },
    )?;
    if kept.is_empty() {
        return Ok((Dropped::Nothing, aside));
    }
    let named = |leaf: &str| kept.iter().map(|(name, _)| name).find(|name| name.ends_with(leaf)).cloned();
    Ok((Dropped::Kept { branch: named("/branch"), snapshot: named("/snapshot") }, aside))
}
