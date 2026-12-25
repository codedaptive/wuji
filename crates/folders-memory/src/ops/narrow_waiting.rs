use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{ConeSet, FolderError};

pub(crate) fn narrow_waiting(memory: &FoldersMemory, folder: &Path, paths: &[String]) -> Result<ConeSet, FolderError> {
    memory.lock().calls.push(Call::NarrowWaiting { folder: folder.into(), paths: paths.to_vec() });
    memory.take("narrow_waiting", |answer| match answer {
        Answer::NarrowWaiting(result) => Ok(result),
        other => Err(other),
    })
}
