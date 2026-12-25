use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{Dropped, FolderError, SetAside};

pub(crate) fn force_remove_set_aside(
    memory: &FoldersMemory, folder: &Path, actor: &str,
) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    memory.lock().calls.push(Call::ForceRemoveSetAside { folder: folder.into(), actor: actor.into() });
    memory.take("force_remove_set_aside", |answer| match answer {
        Answer::ForceRemoveSetAside(result) => Ok(result),
        other => Err(other),
    })
}
