use std::path::Path;

use wuji_api::GitFolder;

use crate::make::FolderError;

pub(crate) fn sparse_listed<G: GitFolder + ?Sized>(git: &G, folder: &Path) -> Result<Vec<String>, FolderError> {
    Ok(git
        .sparse_list(folder)
        .map_err(FolderError::Git)?
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect())
}
