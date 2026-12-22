use std::path::Path;
use crate::{OpRecord, OplogError};

pub fn recover<G: ?Sized + wuji_api::GitRefs>(git: &G, common: &Path) -> Result<Vec<OpRecord>, OplogError> {
    super::recover_in(git, oplog_files::Files::at(common).store())
}
