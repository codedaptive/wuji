use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, FolderRecord};

pub(crate) fn read_folder_record(memory: &FoldersMemory, git_dir: &Path) -> Result<Option<FolderRecord>, FolderError> {
    memory.lock().calls.push(Call::ReadFolderRecord { git_dir: git_dir.into() });
    memory.take("read_folder_record", |answer| match answer {
        Answer::ReadFolderRecord(result) => Ok(result),
        other => Err(other),
    })
}
