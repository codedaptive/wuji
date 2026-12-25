use std::path::Path;

use wuji_api::GitRefs;
use wuji_types::{FolderError, OpRecord};

use crate::make::failed_op_refusal;

pub(crate) fn refs_left<G: GitRefs + ?Sized>(git: &G, folder: &Path, branch: &str, record: &OpRecord) -> Result<FolderError, FolderError> {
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
