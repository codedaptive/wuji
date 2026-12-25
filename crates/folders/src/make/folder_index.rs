use std::path::Path;

use wuji_api::GitFolder;
use wuji_types::{FolderError, IndexTreeError, Oid};

pub(crate) fn folder_index<G: GitFolder + ?Sized>(git: &G, folder: &Path) -> Result<Oid, FolderError> {
    git.index_tree(folder).map_err(|error| match error {
        IndexTreeError::Unmerged { .. } => FolderError::NotSaved { path: folder.to_path_buf() },
        IndexTreeError::Git(e) => FolderError::Git(e),
    })
}
