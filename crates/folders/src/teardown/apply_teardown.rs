use std::path::Path;

use wuji_api::{FileSystem, GitFolder, LogOps};
use wuji_types::{ApplyOutcome, FolderError, LockWait, Op, ProtectedRef};

use super::{apply_teardown_set_aside, Teardown};

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_teardown<G: GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    wait: LockWait<'_>,
) -> Result<ApplyOutcome, FolderError> {
    apply_teardown_set_aside(git, log, fs, common, op, protected, folders, &[], wait)
        .map(|(valued, _)| valued.outcome)
}
