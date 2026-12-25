use wuji_types::Oid;

use crate::release::plan::UnfinishedPlan;
use crate::release::policy::LineVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SettledLine {
    pub version: LineVersion,
    pub given: Option<Vec<Oid>>,
    pub defaults: Option<Vec<Oid>>,
    pub plan: Option<UnfinishedPlan>,
}
