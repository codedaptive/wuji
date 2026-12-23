use std::path::Path;
use wuji_types::{ApplyOutcome, ProtectedRef};
use crate::{OplogError, OpCaller};

pub fn restore<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    common: &Path,
    op_id: &str,
    refs: &[String],
    caller: &OpCaller,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    super::restore_in(git, oplog_files::Files::at(common).store(), op_id, refs, caller, protected)
}
