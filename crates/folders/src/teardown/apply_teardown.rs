use std::path::Path;

use gitio::Git;
use oplog::{ApplyOutcome, Op, ProtectedRef};

use super::{apply_teardown_set_aside, Teardown};
use crate::make::FolderError;

pub(crate) fn apply_teardown(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
) -> Result<ApplyOutcome, FolderError> {
    apply_teardown_set_aside(git, common, op, protected, folders, &[]).map(|(valued, _)| valued.outcome)
}
