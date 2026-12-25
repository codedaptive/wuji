use std::path::Path;

use wuji_api::GitRefs;
use wuji_types::{FolderError, OpRecord};

use crate::make::failed_op_refusal;

pub(crate) fn refs_left<G: GitRefs + ?Sized>(git: &G, folder: &Path, branch: &str, record: &OpRecord) -> Result<FolderError, FolderError> {
    let (moved, at) = if let Some(FolderError::RefMoved { refname, at }) = failed_op_refusal(record) {
        (refname, at)
    } else {
        (branch.to_string(), git.read_ref(branch).map_err(FolderError::Git)?)
    };
    Ok(FolderError::RemovedRefsLeft {
        path: folder.to_path_buf(),
        branch: branch.to_string(),
        moved,
        at,
    })
}
