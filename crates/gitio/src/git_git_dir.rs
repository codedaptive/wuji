use crate::in_folder::in_folder;
use crate::windows_form::windows_form;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::{Path, PathBuf};
use wuji_types::GitError;

pub(crate) fn git_git_dir(git: &Git, folder: &Path) -> Result<PathBuf, GitError> {
    Ok(windows_form(in_folder(folder, || GitVcs::default().own_store(folder))?))
}
