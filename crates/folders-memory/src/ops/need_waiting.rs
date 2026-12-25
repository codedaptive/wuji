use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, Needed};

pub(crate) fn need_waiting(
    memory: &FoldersMemory, folder: &Path, paths: &[String], actor: &str,
) -> Result<Needed, FolderError> {
    memory.lock().calls.push(Call::NeedWaiting {
        folder: folder.into(), paths: paths.to_vec(), actor: actor.into(),
    });
    memory.take("need_waiting", |answer| match answer {
        Answer::NeedWaiting(result) => Ok(result),
        other => Err(other),
    })
}
