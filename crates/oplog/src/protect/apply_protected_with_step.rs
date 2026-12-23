use std::path::Path;
use wuji_types::{Op, ProtectedRef, ValuedOutcome};
use crate::OplogError;

pub fn apply_protected_with_step<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    values: &[(String, String)],
    step: impl FnOnce() -> Result<(), OplogError>,
) -> Result<ValuedOutcome, OplogError> {
    super::apply_protected_with_step_in(git, oplog_files::Files::at(common).store(), op, protected, values, step)
}
