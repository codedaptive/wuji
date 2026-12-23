use wuji_api::{FileSystem, GitFolder, GitHistory, GitRefs, GitRepo, LogOps};
use wuji_types::Oid;

use super::keep_with::keep_with;
use crate::make::{FolderError, LockWait};
use crate::teardown::{FolderLocks, SetAside};

#[allow(clippy::too_many_arguments)]
pub fn keep_set_aside<G: GitRepo + GitRefs + GitHistory + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    zone: &str,
    request: &str,
    k: u32,
    saved: &[(u32, bool)],
    actor: &str,
    wait: LockWait<'_>,
) -> Result<(Oid, Oid, Vec<SetAside>), FolderError> {
    keep_with(git, log, fs, zone, request, k, saved, actor, FolderLocks { wait })
}
