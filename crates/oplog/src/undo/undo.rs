use std::path::Path;
use wuji_types::{ApplyOutcome, OplogError, ProtectedRef};
use crate::OpCaller;

pub fn undo<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    common: &Path,
    scope: &[String],
    caller: &OpCaller,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    super::undo_in(git, oplog_files::Files::at(common).store(), scope, caller, protected)
}
