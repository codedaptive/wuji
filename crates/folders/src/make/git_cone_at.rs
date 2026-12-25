use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::{FolderError, Oid};

use super::cone_kind;
use crate::plan::cone_folders;

pub(crate) fn git_cone_at<G: GitFolder + ?Sized>(
    git: &G, index: &Oid, tree: &Oid, cone: &[String],
) -> Result<Vec<String>, FolderError> {
    cone_folders(cone, |path| {
        let path = Path::new(path);
        Ok(cone_kind(git.path_kind(index, path)?, git.path_kind(tree, path)?))
    })
    .map_err(FolderError::Git)
}
