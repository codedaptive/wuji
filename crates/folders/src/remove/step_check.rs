use std::path::Path;

use gitio::{Git, Oid};

use super::joined_by_content::joined_by_content;
use super::merged_into_zone::merged_into_zone;
use super::remove_step_for::remove_step_for;
use super::step_refusal::step_refusal;
use super::{Joined, RemoveStep};
use crate::make::FolderError;
use crate::plan::{request_branch, zone_branch};
use crate::record::{FolderKind, FolderRecord};

pub(crate) fn step_check(
    git: &Git,
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
    tip: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<Joined, FolderError> {
    let zone_short = zone_branch(&record.zone).map_err(FolderError::Plan)?;
    let zone_ref = format!("refs/heads/{zone_short}");
    let (expected, zone_tip) = match record.kind {
        FolderKind::Zone | FolderKind::Attempt(_) => (String::new(), None),
        FolderKind::Request => {
            let rb = request_branch(&record.zone, request).map_err(FolderError::Plan)?;
            let zone_tip = git
                .read_ref(&zone_ref)
                .map_err(FolderError::Git)?
                .ok_or(FolderError::ZoneBranchMissing { branch: zone_short })?;
            (format!("refs/heads/{rb}"), Some(zone_tip))
        }
    };
    let merge_base = match &zone_tip {
        Some(zone_tip) => git.merge_base(tip, zone_tip).map_err(FolderError::Git)?,
        None => None,
    };
    let step = remove_step_for(record.kind, &expected, head, tip, merge_base.as_ref());
    if let (RemoveStep::NotJoined, Some(zone_tip)) = (step, &zone_tip) {
        if joined_by_content(git, &record.base, zone_tip, tip)? {
            return Ok(Joined::ByContent);
        }
        if merged_into_zone(git, &record.base, zone_tip, tip, receipts)? {
            return Ok(Joined::Merged);
        }
    }
    step_refusal(step, folder, &record.zone, head, &expected, &zone_ref).map_or(Ok(Joined::Contained), Err)
}
