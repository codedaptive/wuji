use std::path::Path;

use gitio::Oid;

use super::attach_head::attach_head;
use super::check_before_make::check_before_make;
use super::make_branch::make_branch;
use super::{record_new_folder, FolderError, FolderSetup, MadeFolder};
use crate::record::{FolderRecord, RequestPartner};

pub(crate) fn make_or_refill(
    setup: &FolderSetup,
    common: &Path,
    wanted: FolderRecord,
    partners: &[RequestPartner],
    branch: &str,
    tip: &Oid,
) -> Result<(FolderRecord, MadeFolder), FolderError> {
    let git = setup.git;
    if let Some(existing) = check_before_make(setup, &wanted, branch)? {
        let git_dir = git.git_dir(&setup.path).map_err(FolderError::Git)?;
        return Ok((existing, MadeFolder { git_dir, refill: true }));
    }
    make_branch(git, &setup.actor, common, branch, tip)?;
    git.worktree_add(&setup.path, tip, None).map_err(FolderError::Git)?;
    attach_head(git, &setup.path, branch)?;
    let git_dir = record_new_folder(git, &setup.path, &wanted, partners)?;
    Ok((wanted, MadeFolder { git_dir, refill: false }))
}
