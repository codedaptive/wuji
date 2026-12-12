use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{ApplyOutcome, Op, PidProbe, ProtectedRef};

use super::{apply_teardown_with, tear_down_folders, SetAside, Teardown};
use crate::make::FolderError;

pub(crate) fn apply_teardown_set_aside(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(ApplyOutcome, Vec<SetAside>), FolderError> {
    apply_teardown_with(git, common, op, protected, folders, &tear_down_folders, pids, folders_wait)
}
