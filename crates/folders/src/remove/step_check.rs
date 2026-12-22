use std::path::Path;

use gitio::{Git, Oid};

use super::joined_by_content::joined_by_content;
use super::merged_into_zone::merged_into_zone;
use super::remove_step_for::remove_step_for;
use super::step_refusal::step_refusal;
use super::{kind_head_step, ContentOn, Joined, RemoveStep};
use crate::make::FolderError;
use crate::plan::{request_branch, zone_branch};
use crate::record::{FolderKind, FolderRecord};

#[allow(clippy::too_many_arguments)]
pub(crate) fn step_check(
    git: &Git,
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
    tip: &Oid,
    origin: Option<&str>,
    recorded: &dyn Fn() -> Result<Option<Option<ContentOn>>, FolderError>,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<Joined, FolderError> {
    let zone_short = zone_branch(&record.zone).map_err(FolderError::Plan)?;
    let zone_ref = format!("refs/heads/{zone_short}");
    let expected = match record.kind {
        FolderKind::Zone | FolderKind::Attempt(_) => String::new(),
        FolderKind::Request => format!("refs/heads/{}", request_branch(&record.zone, request).map_err(FolderError::Plan)?),
    };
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
