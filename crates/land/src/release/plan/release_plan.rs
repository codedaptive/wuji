use wuji_types::Oid;

use super::PlannedBranch;
use crate::release::policy::LineVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleasePlan {
    pub version: LineVersion,
    pub branches: Vec<PlannedBranch>,
    pub policy_commit: Oid,
    pub remotes: Vec<String>,
}
