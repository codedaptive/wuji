use std::path::Path;

use gitio::Git;
use oplog::{Op, ProtectedRef, ValuedOutcome};

use super::{apply_teardown_with, tear_down_folders, SetAside, Teardown};
use crate::make::FolderError;

pub(crate) fn apply_teardown_set_aside(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
    extra: &[(String, String)],
) -> Result<(ValuedOutcome, Vec<SetAside>), FolderError> {
    apply_teardown_with(git, common, op, protected, folders, extra, &tear_down_folders)
}
