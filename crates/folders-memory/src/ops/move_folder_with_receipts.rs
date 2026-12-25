use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, Oid};

pub(crate) fn move_folder_with_receipts(
    memory: &FoldersMemory, folder: &Path, old: &Oid, new: &Oid, saved: bool, actor: &str, index_tree: Option<&Oid>,
) -> Result<(), FolderError> {
    memory.lock().calls.push(Call::MoveFolderWithReceipts {
        folder: folder.into(), old: old.clone(), new: new.clone(), saved, actor: actor.into(),
        index_tree: index_tree.cloned(),
    });
    memory.take("move_folder_with_receipts", |answer| match answer {
        Answer::MoveFolderWithReceipts(result) => Ok(result),
        other => Err(other),
    })
}
