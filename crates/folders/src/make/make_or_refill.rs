use wuji_api::{GitFolder, GitRefs, GitRepo, LogOps};
use wuji_types::Oid;

use super::attach_head::attach_head;
use super::check_before_make::check_before_make;
use super::make_branch::make_branch;
use super::{record_new_folder, FolderError, FolderSetup, MadeFolder};
use crate::record::{FolderRecord, RequestPartner};

pub(crate) fn make_or_refill<G: GitRepo + GitRefs + GitFolder + ?Sized, L: LogOps + ?Sized>(
    setup: &FolderSetup<'_, G>,
    log: &L,
    wanted: FolderRecord,
    partners: &[RequestPartner],
    branch: &str,
    tip: &Oid,
) -> Result<MadeFolder, FolderError> {
    let git = setup.git;
    if check_before_make(setup, &wanted, branch)?.is_some() {
        let git_dir = git.git_dir(&setup.path).map_err(FolderError::Git)?;
        return Ok(MadeFolder { git_dir, refill: true });
    }
    make_branch(git, log, &setup.actor, branch, tip)?;
    git.worktree_add(&setup.path, tip, None).map_err(FolderError::Git)?;
    attach_head(git, &setup.path, branch)?;
    let git_dir = record_new_folder(git, setup.fs, &setup.path, &wanted, partners)?;
    Ok(MadeFolder { git_dir, refill: false })
}
