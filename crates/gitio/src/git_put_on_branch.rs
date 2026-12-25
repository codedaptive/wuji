use crate::in_folder::in_folder;
use crate::label_for_vcs::label_for_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{GitError, OperationLabel};

pub(crate) fn git_put_on_branch(git: &Git, folder: &Path, full_ref: &str, label: Option<&OperationLabel>) -> Result<(), GitError> {
    in_folder(folder, || GitVcs::default().put_on_branch(folder, full_ref, label_for_vcs(label).as_ref()))
}
