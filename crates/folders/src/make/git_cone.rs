use std::path::Path;

use gitio::{Git, Oid};

use super::git_cone_at::git_cone_at;
use super::FolderError;
use crate::plan::{is_whole, PlanError};

pub(crate) fn git_cone(git: &Git, folder: &Path, fallback: &Oid, cone: &[String]) -> Result<Vec<String>, FolderError> {
    if is_whole(cone) {
        return Err(FolderError::Plan(PlanError {
            reason: "\".\" is the whole tree and never goes to git's cone".to_string(),
        }));
    }
    let tree = git.head(folder).map_err(FolderError::Git)?.1.unwrap_or_else(|| fallback.clone());
    git_cone_at(git, &tree, cone)
}
