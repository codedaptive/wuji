use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{FolderError, NeedLog};

pub(crate) fn need_records(memory: &FoldersMemory) -> Result<NeedLog, FolderError> {
    memory.lock().calls.push(Call::NeedRecords);
    memory.take("need_records", |answer| match answer {
        Answer::NeedRecords(result) => Ok(result),
        other => Err(other),
    })
}
