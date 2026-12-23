use wuji_system::System;
use std::path::Path;

use folders::make::read_folder_record;
use gitio::Git;

use super::{repository_error, ContextError, FolderContext};

pub fn read_folder_context(cwd: &Path) -> Result<FolderContext, ContextError> {
    let git = Git::new(cwd);
    let toplevel = git.toplevel().map_err(|error| repository_error(cwd, error))?;
    let git_dir = git.git_dir(&toplevel).map_err(ContextError::Git)?;
    let common = git.common_dir().map_err(ContextError::Git)?;
    match read_folder_record(&System, &git_dir).map_err(ContextError::Record)? {
        Some(record) => Ok(FolderContext { toplevel, git_dir, common, record }),
        None => Err(ContextError::NotAFolder { toplevel }),
    }
}
