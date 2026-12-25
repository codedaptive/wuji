use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, FolderRecord, Oid};

pub(crate) fn set_zone_paths_waiting(
    memory: &FoldersMemory, folder: &Path, paths: &[String], target: Option<&Oid>,
) -> Result<FolderRecord, FolderError> {
    memory.lock().calls.push(Call::SetZonePathsWaiting {
        folder: folder.into(), paths: paths.to_vec(), target: target.cloned(),
    });
    memory.take("set_zone_paths_waiting", |answer| match answer {
        Answer::SetZonePathsWaiting(result) => Ok(result),
        other => Err(other),
    })
}
