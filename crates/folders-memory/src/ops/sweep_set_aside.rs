use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{FolderError, SetAsideSwept};

pub(crate) fn sweep_set_aside(memory: &FoldersMemory) -> Result<SetAsideSwept, FolderError> {
    memory.lock().calls.push(Call::SweepSetAside);
    memory.take("sweep_set_aside", |answer| match answer {
        Answer::SweepSetAside(result) => Ok(result),
        other => Err(other),
    })
}
