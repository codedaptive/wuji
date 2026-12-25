use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, UnsavedOrSkipped};

pub(crate) fn folder_unsaved(
    memory: &FoldersMemory, folder: &Path, volume: Option<u64>,
) -> Result<UnsavedOrSkipped, FolderError> {
    memory.lock().calls.push(Call::FolderUnsaved { folder: folder.into(), volume });
    memory.take("folder_unsaved", |answer| match answer {
        Answer::FolderUnsaved(result) => Ok(result),
        other => Err(other),
    })
}
