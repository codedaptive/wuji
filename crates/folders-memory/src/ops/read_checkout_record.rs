use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{CheckoutRecord, FolderError};

pub(crate) fn read_checkout_record(
    memory: &FoldersMemory, git_dir: &Path,
) -> Result<Option<CheckoutRecord>, FolderError> {
    memory.lock().calls.push(Call::ReadCheckoutRecord { git_dir: git_dir.into() });
    memory.take("read_checkout_record", |answer| match answer {
        Answer::ReadCheckoutRecord(result) => Ok(result),
        other => Err(other),
    })
}
