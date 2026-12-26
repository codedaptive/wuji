use std::path::Path;

use folders::Folders;
use gitio::Git;
use verbs::context::{read_folder_context, repository_error, ContextError, FolderContext};
use wuji_api::GitRepo;
use wuji_system::System;

use crate::with_op_log;

pub(crate) fn folder_context_at(cwd: &Path) -> Result<FolderContext, ContextError> {
    let git = Git::new(cwd);
    if let Some(error) = git.git_dir(cwd).err().filter(|error| error.is_no_folder().is_some()) {
        return Err(ContextError::Git(error));
    }
    let common = git.common_dir().map_err(|error| repository_error(cwd, error))?;
    with_op_log(&git, &common, |log| read_folder_context(&git, &Folders::new(&git, log, &System), cwd))
}
