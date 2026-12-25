use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::PathBuf;
use wuji_types::{FolderError, FolderRecord, Oid, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_zone_folder_waiting(
    memory: &FoldersMemory, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str,
    paths: &[String], start: Option<&Oid>,
) -> Result<FolderRecord, FolderError> {
    memory.lock().calls.push(Call::MakeZoneFolderWaiting {
        path, floor_bytes, sweep, actor, zone: zone.into(), paths: paths.to_vec(), start: start.cloned(),
    });
    memory.take("make_zone_folder_waiting", |answer| match answer {
        Answer::MakeZoneFolderWaiting(result) => Ok(result),
        other => Err(other),
    })
}
