use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, RecordedBase};

pub(crate) fn read_recorded_base(memory: &FoldersMemory, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
    memory.lock().calls.push(Call::ReadRecordedBase { git_dir: git_dir.into() });
    memory.take("read_recorded_base", |answer| match answer {
        Answer::ReadRecordedBase(result) => Ok(result),
        other => Err(other),
    })
}
