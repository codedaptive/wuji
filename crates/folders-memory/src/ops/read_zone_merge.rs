use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, RecordedBase};

pub(crate) fn read_zone_merge(memory: &FoldersMemory, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
    memory.lock().calls.push(Call::ReadZoneMerge { git_dir: git_dir.into() });
    memory.take("read_zone_merge", |answer| match answer {
        Answer::ReadZoneMerge(result) => Ok(result),
        other => Err(other),
    })
}
