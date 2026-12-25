use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::{Path, PathBuf};
use wuji_types::{Dropped, FolderError, SetAside};

pub(crate) fn drop_request_set_aside(
    memory: &FoldersMemory, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>, actor: &str,
) -> Result<(Dropped, Vec<SetAside>), FolderError> {
    memory.lock().calls.push(Call::DropRequestSetAside {
        folder: folder.into(), saved, refused: refused.to_vec(), cap, actor: actor.into(),
    });
    memory.take("drop_request_set_aside", |answer| match answer {
        Answer::DropRequestSetAside(result) => Ok(result),
        other => Err(other),
    })
}
