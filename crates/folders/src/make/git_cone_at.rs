use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::Oid;

use super::FolderError;
use crate::plan::cone_folders;

pub(crate) fn git_cone_at<G: GitFolder + ?Sized>(
    git: &G, tree: &Oid, cone: &[String],
) -> Result<Vec<String>, FolderError> {
    cone_folders(cone, |path| git.path_kind(tree, Path::new(path))).map_err(FolderError::Git)
}
