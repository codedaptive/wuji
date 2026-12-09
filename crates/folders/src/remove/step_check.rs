//! remove's check of a folder's kind, HEAD and branch against its zone: whether its work has joined.
//! No unit test: it reads the zone branch and the merge base with git. remove_step_for_tests covers the kind, HEAD
//! and containment, joined_by_merge_tests the joined decision from a merge, and step_refusal_tests each refusal;
//! tests/folders/removal.rs and removal_receipts.rs cover it through remove and remove_set_aside.

use std::path::Path;

use gitio::{Git, Oid};

use super::merged_into_zone::merged_into_zone;
use super::remove_step_for::remove_step_for;
use super::step_refusal::step_refusal;
use super::RemoveStep;
use crate::make::FolderError;
use crate::plan::{request_branch, zone_branch};
use crate::record::{FolderKind, FolderRecord};

/// Ok when `folder`, a request folder by `record` for `request`, has HEAD (`head`, a full branch name) on its request
/// branch and that branch, at `tip`, is joined. A missing zone branch is ZoneBranchMissing; then remove_step_for
/// decides from the kind, HEAD and whether the zone tip descends from `tip`. A branch it answers NotJoined is joined
/// all the same when `receipts` is given and merged_into_zone says the zone already holds what its own commits change
/// (from the record's base); with no `receipts`, ancestry alone decides. Every other answer is step_refusal's
/// refusal (ZoneFolder, NotAFolder, NotJoined), with nothing changed.
pub(crate) fn step_check(
    git: &Git,
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
    tip: &Oid,
    receipts: Option<&dyn Fn(&Path) -> bool>,
) -> Result<(), FolderError> {
    let zone_short = zone_branch(&record.zone).map_err(FolderError::Plan)?;
    let zone_ref = format!("refs/heads/{zone_short}");
    let (expected, zone_tip) = match record.kind {
        // remove_step_for answers ZoneFolder for a zone record before it reads either; remove_folder answers
        // AttemptFolder for an attempt record before it gets here.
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
    let mut step = remove_step_for(record.kind, &expected, head, tip, merge_base.as_ref());
    if let (RemoveStep::NotJoined, Some(receipts), Some(zone_tip)) = (step, receipts, &zone_tip) {
        if merged_into_zone(git, &record.base, zone_tip, tip, receipts)? {
            step = RemoveStep::Go;
        }
    }
    step_refusal(step, folder, &record.zone, head, &expected, &zone_ref).map_or(Ok(()), Err)
}
