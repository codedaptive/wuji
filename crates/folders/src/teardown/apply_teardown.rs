use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{ApplyOutcome, Op, PidProbe, ProtectedRef};

use super::{apply_teardown_set_aside, Teardown};
use crate::make::FolderError;

pub(crate) fn apply_teardown(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<ApplyOutcome, FolderError> {
    apply_teardown_set_aside(git, common, op, protected, folders, &[], pids, folders_wait)
        .map(|(valued, _)| valued.outcome)
}
