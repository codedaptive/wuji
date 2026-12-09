//! apply_teardown: one teardown op whose caller takes only its outcome.
//! No unit test: it runs git and appends to the op log. Covered by the removal, sweep and attempts ZITs in
//! tests/folders/.

use std::path::Path;

use gitio::Git;
use oplog::{ApplyOutcome, Op, ProtectedRef};

use super::{apply_teardown_set_aside, Teardown};
use crate::make::FolderError;

/// apply_teardown_set_aside(`git`, `common`, `op`, `protected`, `folders`), whose doc is the full contract, answering
/// its outcome alone: a folder set aside here (one whose Teardown names it) is left, with its record file, to
/// sweep_set_aside.
pub(crate) fn apply_teardown(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
) -> Result<ApplyOutcome, FolderError> {
    apply_teardown_set_aside(git, common, op, protected, folders).map(|(outcome, _)| outcome)
}
