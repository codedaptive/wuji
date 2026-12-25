use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{FolderError, FolderLeft};

pub(crate) fn uninit_folder_checks(memory: &FoldersMemory) -> Result<Vec<FolderLeft>, FolderError> {
    memory.lock().calls.push(Call::UninitFolderChecks);
    memory.take("uninit_folder_checks", |answer| match answer {
        Answer::UninitFolderChecks(result) => Ok(result),
        other => Err(other),
    })
}
