use std::path::Path;

use wuji_api::GitFolder;

use super::git_cone;
use wuji_types::{FolderError, Oid};
use crate::plan::is_whole;

pub(crate) fn fill_folder<G: GitFolder + ?Sized>(
    git: &G, path: &Path, base: &Oid, cone: &[String],
) -> Result<(), FolderError> {
    if is_whole(cone) {
        return git.sparse_off(path).map_err(FolderError::Git);
    }
    git.sparse_set(path, &git_cone(git, path, base, cone)?).map_err(FolderError::Git)
}
