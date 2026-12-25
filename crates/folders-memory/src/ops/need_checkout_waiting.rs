use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{CheckoutRecord, FolderError};

pub(crate) fn need_checkout_waiting(
    memory: &FoldersMemory, folder: &Path, paths: &[String],
) -> Result<CheckoutRecord, FolderError> {
    memory.lock().calls.push(Call::NeedCheckoutWaiting { folder: folder.into(), paths: paths.to_vec() });
    memory.take("need_checkout_waiting", |answer| match answer {
        Answer::NeedCheckoutWaiting(result) => Ok(result),
        other => Err(other),
    })
}
