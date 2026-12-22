use std::path::Path;
use crate::{Op, OplogError, ApplyOutcome};

pub fn apply<G: ?Sized + wuji_api::GitRefs>(git: &G, common: &Path, op: &Op) -> Result<ApplyOutcome, OplogError> {
    super::apply_in(git, oplog_files::Files::at(common).store(), op)
}
