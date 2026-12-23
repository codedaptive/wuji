use std::path::Path;

use wuji_api::{FileSystem, GitFolder, LogOps};
use wuji_types::{Op, ProtectedRef, ValuedOutcome};

use super::{apply_teardown_with, tear_down_folders, SetAside, Teardown};
use crate::make::{FolderError, LockWait};

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_teardown_set_aside<G: GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    extra: &[(String, String)],
    wait: LockWait<'_>,
) -> Result<(ValuedOutcome, Vec<SetAside>), FolderError> {
    apply_teardown_with(git, log, fs, common, op, protected, folders, extra, &tear_down_folders, wait)
}
