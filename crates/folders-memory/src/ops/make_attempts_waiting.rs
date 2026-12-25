use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::PathBuf;
use wuji_types::{AttemptsStopped, FolderRecord, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_attempts_waiting(
    memory: &FoldersMemory, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str,
    request: &str, paths: &[String], n: u32,
) -> Result<Vec<FolderRecord>, AttemptsStopped> {
    memory.lock().calls.push(Call::MakeAttemptsWaiting {
        path, floor_bytes, sweep, actor, zone: zone.into(), request: request.into(), paths: paths.to_vec(), n,
    });
    memory.take("make_attempts_waiting", |answer| match answer {
        Answer::MakeAttemptsWaiting(result) => Ok(result),
        other => Err(other),
    })
}
