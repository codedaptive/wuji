use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, RecordedBase};

pub(crate) fn set_zone_merge(
    memory: &FoldersMemory, folder: &Path, merge: Option<&RecordedBase>,
) -> Result<(), FolderError> {
    memory.lock().calls.push(Call::SetZoneMerge { folder: folder.into(), merge: merge.cloned() });
    memory.take("set_zone_merge", |answer| match answer {
        Answer::SetZoneMerge(result) => Ok(result),
        other => Err(other),
    })
}
