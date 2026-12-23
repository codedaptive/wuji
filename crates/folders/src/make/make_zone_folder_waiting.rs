use wuji_api::{GitFolder, GitRefs, GitRepo, LogOps};
use wuji_types::Oid;

use super::attach_head::attach_head;
use super::check_before_make::check_before_make;
use super::make_branch::make_branch;
use super::with_folders_lock::with_folders_lock;
use super::zone_start_for::zone_start_for;
use super::{checkout_made, record_new_folder, FolderError, FolderSetup, LockWait, MadeFolder, ZoneStart};
use crate::plan::{zone_branch, zone_sparse_paths};
use crate::record::{FolderKind, FolderRecord};

pub fn make_zone_folder_waiting<G: GitRepo + GitRefs + GitFolder + ?Sized, L: LogOps>(
    setup: &FolderSetup<'_, G>,
    log: &L,
    zone: &str,
    paths: &[String],
    start: Option<&Oid>,
    wait: LockWait<'_>,
) -> Result<FolderRecord, FolderError> {
    let zb = zone_branch(zone).map_err(FolderError::Plan)?;
    let cone = zone_sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git = setup.git;
    let made = with_folders_lock(log, &format!("folders:make:{zb}"), wait, || {
        let tip = git.read_ref(&format!("refs/heads/{zb}")).map_err(FolderError::Git)?;
        let zone_start = zone_start_for(tip.as_ref(), start, &zb)?;
        let base = match &zone_start {
            ZoneStart::Existing(oid) | ZoneStart::Create(oid) => oid.clone(),
        };
        let wanted = FolderRecord {
            kind: FolderKind::Zone,
            zone: zone.to_string(),
            request: None,
            base: base.clone(),
            work_order_paths: cone,
            needed_paths: Vec::new(),
            parent: None,
        };
        if check_before_make(setup, &wanted, &zb)?.is_some() {
            let git_dir = git.git_dir(&setup.path).map_err(FolderError::Git)?;
            return Ok(MadeFolder { git_dir, refill: true });
        }
        if let ZoneStart::Create(_) = zone_start {
            make_branch(git, log, &setup.actor, &zb, &base)?;
        }
        git.worktree_add(&setup.path, &base, None).map_err(FolderError::Git)?;
        attach_head(git, &setup.path, &zb)?;
        let git_dir = record_new_folder(git, setup.fs, &setup.path, &wanted, &[])?;
        Ok(MadeFolder { git_dir, refill: false })
    })?;
    checkout_made(git, log, setup.fs, &setup.path, &made, &format!("folder:make:{zb}"), wait)
}
