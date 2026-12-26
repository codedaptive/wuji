use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::{Path, PathBuf};
use wuji_types::{FolderError, Removed, SetAside};

pub(crate) fn remove_set_aside(
    memory: &FoldersMemory, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>,
    origin: Option<&str>, actor: &str,
) -> Result<(Removed, Vec<SetAside>), FolderError> {
    memory.lock().calls.push(Call::RemoveSetAside {
        folder: folder.into(), saved, refused: refused.to_vec(), cap, origin: origin.map(Into::into),
        actor: actor.into(),
    });
    memory.take("remove_set_aside", |answer| match answer {
        Answer::RemoveSetAside(result) => Ok(result),
        other => Err(other),
    })
}
