use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::Path;
use wuji_types::{FolderError, FolderRecord, RecordedBase};

pub(crate) fn rewrite_request_base(
    memory: &FoldersMemory, folder: &Path, base: &RecordedBase,
) -> Result<FolderRecord, FolderError> {
    memory.lock().calls.push(Call::RewriteRequestBase { folder: folder.into(), base: base.clone() });
    memory.take("rewrite_request_base", |answer| match answer {
        Answer::RewriteRequestBase(result) => Ok(result),
        other => Err(other),
    })
}
