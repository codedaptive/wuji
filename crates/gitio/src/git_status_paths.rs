use crate::in_folder::in_folder;
use crate::status_paths_from_changes::status_paths_from_changes;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{GitError, StatusPaths};

impl Git {
    pub fn status_paths(&self, folder: &Path) -> Result<StatusPaths, GitError> {
        in_folder(folder, || GitVcs::default().working_copy_changes(folder)).map(status_paths_from_changes)
    }
}
