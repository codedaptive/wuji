use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_types::{FolderError, Presence, Worktree};

pub(crate) fn folder_presence(memory: &FoldersMemory, worktree: &Worktree) -> Result<Presence, FolderError> {
    memory.lock().calls.push(Call::FolderPresence { worktree: worktree.clone() });
    memory.take("folder_presence", |answer| match answer {
        Answer::FolderPresence(result) => Ok(result),
        other => Err(other),
    })
}
