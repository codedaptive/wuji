use std::path::Path;

use wuji_api::GitFolder;

use super::{git_cone, refill_cone, FolderError};
use crate::plan::is_whole;
use crate::record::FolderRecord;

pub(crate) fn fill_folder<G: GitFolder + ?Sized>(
    git: &G, path: &Path, record: &FolderRecord,
) -> Result<(), FolderError> {
    let cone = refill_cone(record)?;
    if is_whole(&cone) {
        return git.sparse_off(path).map_err(FolderError::Git);
    }
    git.sparse_set(path, &git_cone(git, path, &record.base, &cone)?).map_err(FolderError::Git)
}
