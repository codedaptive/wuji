use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{Op, PidProbe, ProtectedRef, ValuedOutcome};

use super::{apply_teardown_with, tear_down_folders, SetAside, Teardown};
use crate::make::FolderError;

#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_teardown_set_aside(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    extra: &[(String, String)],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<(ValuedOutcome, Vec<SetAside>), FolderError> {
    apply_teardown_with(git, common, op, protected, folders, extra, &tear_down_folders, pids, folders_wait)
}
