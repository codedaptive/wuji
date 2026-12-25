use crate::{FoldersCall as Call, FoldersMemory, FoldersMemoryAnswer as Answer};
use std::path::PathBuf;
use wuji_types::{CheckoutRecord, FolderError, Oid, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(crate) fn make_checkout_folder_waiting(
    memory: &FoldersMemory, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, parent: &str,
    branch: &str, paths: &[String], start: &Oid,
) -> Result<CheckoutRecord, FolderError> {
    memory.lock().calls.push(Call::MakeCheckoutFolderWaiting {
        path, floor_bytes, sweep, actor, parent: parent.into(), branch: branch.into(), paths: paths.to_vec(),
        start: start.clone(),
    });
    memory.take("make_checkout_folder_waiting", |answer| match answer {
        Answer::MakeCheckoutFolderWaiting(result) => Ok(result),
        other => Err(other),
    })
}
