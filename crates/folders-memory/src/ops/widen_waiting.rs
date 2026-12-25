use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{sparse_paths, ConeSet, FolderError};

pub(crate) fn widen_waiting(memory: &FoldersMemory, folder: &Path, paths: &[String]) -> Result<ConeSet, FolderError> {
    memory.lock().calls.push(Call::WidenWaiting { folder: folder.into(), paths: paths.to_vec() });
    sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    memory.take("widen_waiting", |answer| match answer {
        Answer::WidenWaiting(result) => Ok(result),
        other => Err(other),
    })
}
