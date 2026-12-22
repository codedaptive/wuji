use std::path::Path;

use gitio::{Git, Oid};

use super::FolderError;
use crate::plan::cone_folders;

pub(super) fn git_cone_at(git: &Git, tree: &Oid, cone: &[String]) -> Result<Vec<String>, FolderError> {
    cone_folders(cone, |path| git.path_kind(tree, Path::new(path))).map_err(FolderError::Git)
}
