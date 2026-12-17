use std::time::Duration;

use super::make_or_refill::make_or_refill;
use super::with_folders_lock::with_folders_lock;
use super::{checkout_made, FolderError, FolderSetup};
use crate::plan::{request_branch, sparse_paths, zone_branch};
use crate::record::{FolderKind, FolderRecord};

pub fn make_request_folder_waiting(
    setup: &FolderSetup,
    zone: &str,
    request: &str,
    paths: &[String],
    folders_wait: Duration,
) -> Result<FolderRecord, FolderError> {
    let zb = zone_branch(zone).map_err(FolderError::Plan)?;
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let cone = sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git = setup.git;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let (_, made) = with_folders_lock(git, &common, &format!("folders:make:{rb}"), folders_wait, setup.pids, || {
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
        make_or_refill(setup, &common, wanted, &[], &rb, &tip)
    })?;
    checkout_made(git, &common, &setup.path, &made, &format!("folder:make:{rb}"), folders_wait, setup.pids)
}
