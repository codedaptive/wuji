use crate::in_folder::in_folder;
use crate::oid_from_revision::oid_from_revision;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{GitError, Oid};

pub(crate) fn git_head(git: &Git, folder: &Path) -> Result<(Option<String>, Option<Oid>), GitError> {
    let checked_out = in_folder(folder, || GitVcs::default().checked_out(folder))?;
    Ok((checked_out.branch, checked_out.revision.map(oid_from_revision).transpose()?))
}
