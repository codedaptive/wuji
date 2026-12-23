use std::path::Path;
use wuji_types::{ApplyOutcome, Op};
use crate::OplogError;

pub fn apply<G: ?Sized + wuji_api::GitRefs>(git: &G, common: &Path, op: &Op) -> Result<ApplyOutcome, OplogError> {
    super::apply_in(git, oplog_files::Files::at(common).store(), op)
}
