use std::path::Path;
use wuji_types::{ApplyOutcome, Op, ProtectedRef};
use crate::OplogError;

pub fn apply_protected<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
) -> Result<ApplyOutcome, OplogError> {
    super::apply_protected_in(git, oplog_files::Files::at(common).store(), op, protected)
}
