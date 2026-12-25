use crate::release::plan::{PinnedRole, UnfinishedPlan};
use crate::release::policy::LineVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SettledLine {
    pub version: LineVersion,
    pub given: Option<Vec<PinnedRole>>,
    pub defaults: Option<Vec<PinnedRole>>,
    pub plan: Option<UnfinishedPlan>,
}
