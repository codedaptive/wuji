use std::path::Path;

use wuji_api::{GitHistory, GitObjects, GitRefs};
use wuji_types::Oid;

use super::joined_by_content::joined_by_content;
use super::merged_into_zone::merged_into_zone;
use super::remove_step_for::remove_step_for;
use super::step_refusal::step_refusal;
use super::{head_refs_for, kind_head_step, ContentOn, HeadRefs, JoinReads, Joined, RemoveStep};
use crate::make::FolderError;
use crate::record::FolderRecord;

pub(crate) fn step_check<G: GitRefs + GitHistory + GitObjects + ?Sized>(
    git: &G,
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
    tip: &Oid,
    reads: JoinReads<'_>,
) -> Result<Joined, FolderError> {
    let JoinReads { origin, recorded, receipts } = reads;
    let HeadRefs { zone_short, zone_ref, expected } = head_refs_for(record, request)?;
    let refusal = |step| step_refusal(step, folder, &record.zone, head, &expected, &zone_ref);
    if let Some(error) = kind_head_step(record.kind, &expected, head).and_then(refusal) {
        return Err(error);
    }
    if let Some(on) = recorded()? {
        return Ok(Joined::Recorded(on));
    }
    let zone_tip = git
        .read_ref(&zone_ref)
        .map_err(FolderError::Git)?
        .ok_or(FolderError::ZoneBranchMissing { branch: zone_short })?;
    let merge_base = git.merge_base(tip, &zone_tip).map_err(FolderError::Git)?;
    let step = remove_step_for(record.kind, &expected, head, tip, merge_base.as_ref());
    if step == RemoveStep::NotJoined {
        if joined_by_content(git, &record.base, &zone_tip, tip)? {
            return Ok(Joined::ByContent(ContentOn::Zone));
        }
        let origin_tip = origin.map(|name| git.read_ref(name)).transpose().map_err(FolderError::Git)?.flatten();
        if let Some(origin_tip) = origin_tip {
            if joined_by_content(git, &record.base, &origin_tip, tip)? {
                return Ok(Joined::ByContent(ContentOn::Origin));
            }
        }
        if merged_into_zone(git, &record.base, &zone_tip, tip, receipts)? {
            return Ok(Joined::Merged);
        }
    }
    refusal(step).map_or(Ok(Joined::Contained), Err)
}
