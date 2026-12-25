use wuji_api::{GitFolder, GitRefs, LogOps};
use wuji_types::{FolderError, Oid};

use super::attach_head::attach_head;
use super::{make_branch, FolderSetup};

pub(crate) fn make_on_new_branch<G: GitRefs + GitFolder + ?Sized, L: LogOps + ?Sized>(
    setup: &FolderSetup<'_, G>,
    log: &L,
    branch: &str,
    tip: &Oid,
) -> Result<(), FolderError> {
    make_branch(setup.git, log, &setup.actor, branch, tip)?;
    setup.git.worktree_add(&setup.path, tip, None).map_err(FolderError::Git)?;
    attach_head(setup.git, &setup.path, branch)
}
