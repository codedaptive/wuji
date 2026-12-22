use super::HeadRefs;
use crate::make::FolderError;
use crate::plan::{request_branch, zone_branch};
use crate::record::{FolderKind, FolderRecord};

pub(crate) fn head_refs_for(record: &FolderRecord, request: &str) -> Result<HeadRefs, FolderError> {
    let zone_short = zone_branch(&record.zone).map_err(FolderError::Plan)?;
    let zone_ref = format!("refs/heads/{zone_short}");
    let expected = match record.kind {
        FolderKind::Zone | FolderKind::Attempt(_) => String::new(),
        FolderKind::Request => format!("refs/heads/{}", request_branch(&record.zone, request).map_err(FolderError::Plan)?),
    };
    Ok(HeadRefs { expected, zone_short, zone_ref })
}
