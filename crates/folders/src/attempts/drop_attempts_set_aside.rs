use wuji_api::{FileSystem, GitFolder, GitHistory, GitRefs, GitRepo, LogOps};

use super::drop_with::drop_with;
use crate::make::{FolderError, LockWait};
use crate::teardown::SetAside;

#[allow(clippy::too_many_arguments)]
pub fn drop_attempts_set_aside<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    zone: &str,
    request: &str,
    saved: &[(u32, bool)],
    actor: &str,
    wait: LockWait<'_>,
) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
    drop_with(git, log, fs, zone, request, saved, actor, wait)
}
