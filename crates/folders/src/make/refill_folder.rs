use std::path::Path;

use wuji_api::GitFolder;

use super::refill_cone::refill_cone;
use super::skip_refill::skip_refill;
use super::{git_cone, FolderError};
use crate::plan::is_whole;
use crate::record::FolderRecord;

pub(crate) fn refill_folder<G: GitFolder + ?Sized>(
    git: &G, path: &Path, existing: FolderRecord,
) -> Result<FolderRecord, FolderError> {
    let refill = refill_cone(&existing)?;
    if skip_refill(&git.status_paths(path).map_err(FolderError::Git)?) {
        return Ok(existing);
    }
    if is_whole(&refill) {
        if !git.is_sparse(path).map_err(FolderError::Git)? {
            git.sparse_off(path).map_err(FolderError::Git)?;
        }
        return Ok(existing);
    }
    let cone = git_cone(git, path, &existing.base, &refill)?;
    git.sparse_set(path, &cone).map_err(FolderError::Git)?;
    Ok(existing)
}
