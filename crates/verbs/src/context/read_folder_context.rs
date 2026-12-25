use std::path::Path;

use wuji_api::{FoldersOps, GitRepo};
use wuji_types::ListedRecord;

use super::{repository_error, ContextError, FolderContext};

pub fn read_folder_context<G, F>(git: &G, folders: &F, cwd: &Path) -> Result<FolderContext, ContextError>
where
    G: GitRepo + ?Sized,
    F: FoldersOps + ?Sized,
{
    let toplevel = git.toplevel().map_err(|error| repository_error(cwd, error))?;
    let git_dir = git.git_dir(&toplevel).map_err(ContextError::Git)?;
    let common = git.common_dir().map_err(ContextError::Git)?;
    let record = match folders.read_folder_record(&git_dir).map_err(ContextError::Record)? {
        Some(record) => Some(ListedRecord::Folder(record)),
        None => folders.read_checkout_record(&git_dir).map_err(ContextError::Record)?.map(ListedRecord::Checkout),
    };
    match record {
        Some(record) => Ok(FolderContext { toplevel, git_dir, common, record }),
        None => Err(ContextError::NotAFolder { toplevel }),
    }
}
