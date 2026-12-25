use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{CheckoutRecord, FolderError, Oid};

pub(crate) fn rewrite_checkout_base(
    memory: &FoldersMemory, folder: &Path, base: &Oid,
) -> Result<CheckoutRecord, FolderError> {
    memory.lock().calls.push(Call::RewriteCheckoutBase { folder: folder.into(), base: base.clone() });
    memory.take("rewrite_checkout_base", |answer| match answer {
        Answer::RewriteCheckoutBase(result) => Ok(result),
        other => Err(other),
    })
}
