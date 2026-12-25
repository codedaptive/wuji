use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::{FolderError, Oid, PlanError};

use super::{folder_index, git_cone_at};
use crate::plan::is_whole;

pub(crate) fn git_cone<G: GitFolder + ?Sized>(
    git: &G, folder: &Path, fallback: &Oid, cone: &[String],
) -> Result<Vec<String>, FolderError> {
    if is_whole(cone) {
        return Err(FolderError::Plan(PlanError {
            reason: "\".\" is the whole tree and never goes to git's cone".to_string(),
        }));
    }
    let tree = git.head(folder).map_err(FolderError::Git)?.1.unwrap_or_else(|| fallback.clone());
    let index = folder_index(git, folder)?;
    git_cone_at(git, &index, &tree, cone)
}
