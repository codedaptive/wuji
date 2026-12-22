use std::path::Path;

use super::step_refusal::step_refusal;
use super::{head_refs_for, kind_head_step};
use crate::make::FolderError;
use crate::record::FolderRecord;

pub(crate) fn head_refusal(
    folder: &Path,
    record: &FolderRecord,
    request: &str,
    head: &str,
) -> Result<(), FolderError> {
    let refs = head_refs_for(record, request)?;
    if let Some(error) = kind_head_step(record.kind, &refs.expected, head)
        .and_then(|step| step_refusal(step, folder, &record.zone, head, &refs.expected, &refs.zone_ref))
    {
        return Err(error);
    }
    Ok(())
}
