use std::path::Path;

use wuji_api::GitFolder;

use wuji_types::FolderError;

pub(crate) fn attach_head<G: GitFolder + ?Sized>(git: &G, folder: &Path, branch: &str) -> Result<(), FolderError> {
    git.put_on_branch(folder, &format!("refs/heads/{branch}"), None).map_err(FolderError::Git)
}
