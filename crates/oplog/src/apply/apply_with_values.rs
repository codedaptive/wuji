use std::path::Path;
use wuji_types::{Op, ValuedOutcome};
use crate::OplogError;

pub fn apply_with_values<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    common: &Path,
    op: &Op,
    values: &[(String, String)],
) -> Result<ValuedOutcome, OplogError> {
    super::apply_with_values_in(git, oplog_files::Files::at(common).store(), op, values)
}
