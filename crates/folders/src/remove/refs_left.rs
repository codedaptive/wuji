//! refs_left: the refusal for a folder-remove or folder-drop op whose record is Failed.
//! No unit test: it reads the branch with git. failed_op_refusal_tests covers the failed record; tests/folders/
//! removal.rs covers it through remove_set_aside.

use std::path::Path;

use gitio::Git;
use oplog::OpRecord;

use crate::make::{failed_op_refusal, FolderError};

/// The refusal for a Failed `record`: StepRefused as failed_op_refusal gives it, the step having refused; otherwise
/// the step ran, so RemovedRefsLeft for `folder`, naming the stale ref, or `branch` and where it is now when the
/// record names none.
pub(crate) fn refs_left(git: &Git, folder: &Path, branch: &str, record: &OpRecord) -> Result<FolderError, FolderError> {
    let (moved, at) = match failed_op_refusal(record) {
        Some(FolderError::RefMoved { refname, at }) => (refname, at),
        Some(other) => return Ok(other),
        None => (branch.to_string(), git.read_ref(branch).map_err(FolderError::Git)?),
    };
    Ok(FolderError::RemovedRefsLeft {
        path: folder.to_path_buf(),
        branch: branch.to_string(),
        moved,
        at,
    })
}
