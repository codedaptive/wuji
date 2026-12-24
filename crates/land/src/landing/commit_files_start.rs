use crate::landing::LandingState;
use std::path::PathBuf;
use wuji_types::Oid;

pub(crate) struct CommitFilesStart {
    pub(crate) integration_ref: String,
    pub(crate) tip: Oid,
    pub(crate) common: PathBuf,
    pub(crate) resolved: LandingState,
}
