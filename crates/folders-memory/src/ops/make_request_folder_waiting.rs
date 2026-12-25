use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::PathBuf;
use wuji_types::{FolderError, FolderRecord, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_request_folder_waiting(
    memory: &FoldersMemory, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str,
    request: &str, paths: &[String],
) -> Result<FolderRecord, FolderError> {
    memory.lock().calls.push(Call::MakeRequestFolderWaiting {
        path, floor_bytes, sweep, actor, zone: zone.into(), request: request.into(), paths: paths.to_vec(),
    });
    memory.take("make_request_folder_waiting", |answer| match answer {
        Answer::MakeRequestFolderWaiting(result) => Ok(result),
        other => Err(other),
    })
}
