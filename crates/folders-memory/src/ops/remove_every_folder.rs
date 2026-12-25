use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::PathBuf;
use wuji_types::{FolderError, Removed, SetAside};

pub(crate) fn remove_every_folder(
    memory: &FoldersMemory, actor: &str,
) -> Result<(Vec<(PathBuf, Removed)>, Vec<SetAside>), FolderError> {
    memory.lock().calls.push(Call::RemoveEveryFolder { actor: actor.into() });
    memory.take("remove_every_folder", |answer| match answer {
        Answer::RemoveEveryFolder(result) => Ok(result),
        other => Err(other),
    })
}
