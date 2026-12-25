use std::path::PathBuf;

use crate::Oid;

use super::ProbeOutcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    pub commit: Oid,
    pub outcome: ProbeOutcome,
    pub folder: PathBuf,
}
