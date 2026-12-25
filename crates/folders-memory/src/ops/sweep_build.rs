use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{FolderError, SweepBuildOutcome};

pub(crate) fn sweep_build(memory: &FoldersMemory, now: u64, idle_days: u64) -> Result<SweepBuildOutcome, FolderError> {
    memory.lock().calls.push(Call::SweepBuild { now, idle_days });
    memory.take("sweep_build", |answer| match answer {
        Answer::SweepBuild(result) => Ok(result),
        other => Err(other),
    })
}
