use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::{IndexTreeError, Oid};

use super::{cone_kind, FolderError};
use crate::plan::{cone_folders, is_whole, PlanError};

pub(crate) fn git_cone<G: GitFolder + ?Sized>(
    git: &G, folder: &Path, fallback: &Oid, cone: &[String],
) -> Result<Vec<String>, FolderError> {
    if is_whole(cone) {
        return Err(FolderError::Plan(PlanError {
            reason: "\".\" is the whole tree and never goes to git's cone".to_string(),
        }));
    }
    let tree = git.head(folder).map_err(FolderError::Git)?.1.unwrap_or_else(|| fallback.clone());
    let index = git.index_tree(folder).map_err(|error| match error {
        IndexTreeError::Unmerged { .. } => FolderError::NotSaved { path: folder.to_path_buf() },
        IndexTreeError::Git(e) => FolderError::Git(e),
    })?;
    cone_folders(cone, |path| {
        let path = Path::new(path);
        Ok(cone_kind(git.path_kind(&index, path)?, git.path_kind(&tree, path)?))
    })
    .map_err(FolderError::Git)
}
