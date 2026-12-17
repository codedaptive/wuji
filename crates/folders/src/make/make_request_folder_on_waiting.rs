use std::time::Duration;

use gitio::Oid;

use super::make_or_refill::make_or_refill;
use super::other_base_refusal::other_base_refusal;
use super::read_record_and_partners::read_record_and_partners;
use super::with_folders_lock::with_folders_lock;
use super::{checkout_made, existing_folder, repeat_decision, FolderError, FolderSetup, Repeat};
use crate::plan::{check_partner, request_branch, sparse_paths, zone_branch};
use crate::record::{FolderKind, FolderRecord, RecordedBase};

pub fn make_request_folder_on_waiting(
    setup: &FolderSetup,
    zone: &str,
    request: &str,
    paths: &[String],
    base: &RecordedBase,
    folders_wait: Duration,
) -> Result<FolderRecord, FolderError> {
    let zb = zone_branch(zone).map_err(FolderError::Plan)?;
    let rb = request_branch(zone, request).map_err(FolderError::Plan)?;
    let cone = sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    for partner in &base.partners {
        check_partner(partner).map_err(FolderError::Plan)?;
    }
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
            base: base.base.clone(),
            work_order_paths: cone,
            needed_paths: Vec::new(),
            parent: Some(zb.clone()),
        };
        if let Some(refusal) = repeat_refusal(setup, &wanted, base, &tip, &rb)? {
            return Err(refusal);
        }
        make_or_refill(setup, &common, wanted, &base.partners, &rb, &base.base)
    })?;
    checkout_made(git, &common, &setup.path, &made, &format!("folder:make:{rb}"), folders_wait, setup.pids)
}

fn repeat_refusal(
    setup: &FolderSetup,
    wanted: &FolderRecord,
    base: &RecordedBase,
    tip: &Oid,
    branch: &str,
) -> Result<Option<FolderError>, FolderError> {
    let Some(existing) = existing_folder(setup.git, &setup.path)? else {
        return Ok(None);
    };
    if repeat_decision(wanted, &existing) == Repeat::Different {
        return Ok(None);
    }
    let git_dir = setup.git.git_dir(&setup.path).map_err(FolderError::Git)?;
    let partners = read_record_and_partners(&git_dir)?.map(|read| read.partners).unwrap_or_default();
    if base.partners.is_empty() && base.base == *tip && partners.is_empty() {
        return Ok(None);
    }
    Ok(other_base_refusal(base, &existing, &partners, branch, &setup.path))
}
