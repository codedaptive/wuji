use wuji_types::Oid;

use super::{RecordStep, RunEnding};
use crate::release::policy::LineVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RecordFields {
    pub version: Option<LineVersion>,
    pub policy_commit: Option<Oid>,
    pub remotes: Vec<String>,
    pub starts: Vec<(String, Oid)>,
    pub step: RecordStep,
    pub ending: Option<RunEnding>,
    pub finishes: Option<String>,
}
