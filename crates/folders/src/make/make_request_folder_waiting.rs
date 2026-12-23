use wuji_api::{GitFolder, GitRefs, GitRepo, LogOps};

use super::make_or_refill::make_or_refill;
use super::with_folders_lock::with_folders_lock;
use super::{checkout_made, FolderError, FolderSetup, LockWait};
use crate::plan::{request_branch, sparse_paths, zone_branch};
use crate::record::{FolderKind, FolderRecord};

pub fn make_request_folder_waiting<G: GitRepo + GitRefs + GitFolder + ?Sized, L: LogOps>(
    setup: &FolderSetup<'_, G>,
    log: &L,
    zone: &str,
    request: &str,
    paths: &[String],
    wait: LockWait<'_>,
) -> Result<FolderRecord, FolderError> {
    let zb = zone_branch(zone).map_err(FolderError::Plan)?;
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let cone = sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git = setup.git;
    let made = with_folders_lock(log, &format!("folders:make:{rb}"), wait, || {
        let tip = git
            .read_ref(&format!("refs/heads/{zb}"))
            .map_err(FolderError::Git)?
            .ok_or_else(|| FolderError::ZoneBranchMissing { branch: zb.clone() })?;
        let wanted = FolderRecord {
            kind: FolderKind::Request,
            zone: zone.to_string(),
            request: Some(request.to_string()),
            base: tip.clone(),
            work_order_paths: cone,
            needed_paths: Vec::new(),
            parent: Some(zb.clone()),
        };
        make_or_refill(setup, log, wanted, &[], &rb, &tip)
    })?;
    checkout_made(git, log, setup.fs, &setup.path, &made, &format!("folder:make:{rb}"), wait)
}
