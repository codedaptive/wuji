use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitHistory, GitRefs, GitRepo, LogOps};
use wuji_types::ApplyOutcome;

use super::{drop_op, tear_down_dropped, DropRefs};
use crate::make::FolderError;
use crate::remove::{branch_moved, refs_left};
use crate::teardown::{FolderLocks, apply_teardown_with, SetAside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_drop<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    op_id: String,
    refs: DropRefs<'_>,
    actor: &str,
    folders: &[Teardown],
    locks: FolderLocks<'_>,
) -> Result<Vec<SetAside>, FolderError> {
    let DropRefs { branch, tip, snap, kept } = refs;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let op = drop_op(op_id, actor.to_string(), log.unix_now(), branch, tip, snap, kept).map_err(FolderError::Git)?;
    let (valued, aside) = apply_teardown_with(
        git, log, fs, &common, &op, &[], folders, &[], &tear_down_dropped, locks.wait,
    )?;
    match valued.outcome {
        ApplyOutcome::Done(_) => Ok(aside),
        ApplyOutcome::Failed(record) => Err(refs_left(git, folder, branch, &record)?),
        ApplyOutcome::Repeated(_) => Err(branch_moved(branch, git.read_ref(branch).map_err(FolderError::Git)?)),
    }
}
