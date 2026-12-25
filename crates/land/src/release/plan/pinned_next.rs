use wuji_types::Oid;

use super::PinnedRole;
use crate::release::policy::LineVersion;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinnedNext {
    pub version: LineVersion,
    pub from: Vec<PinnedRole>,
    pub policy_at: Oid,
}
