use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::PathBuf;
use wuji_types::{FolderError, FolderRecord, RecordedBase, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_request_folder_on_waiting(
    memory: &FoldersMemory, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str,
    request: &str, paths: &[String], base: &RecordedBase,
) -> Result<FolderRecord, FolderError> {
    memory.lock().calls.push(Call::MakeRequestFolderOnWaiting {
        path, floor_bytes, sweep, actor, zone: zone.into(), request: request.into(), paths: paths.to_vec(),
        base: base.clone(),
    });
    memory.take("make_request_folder_on_waiting", |answer| match answer {
        Answer::MakeRequestFolderOnWaiting(result) => Ok(result),
        other => Err(other),
    })
}
