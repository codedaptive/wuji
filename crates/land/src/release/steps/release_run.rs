use wuji_types::Oid;

use crate::release::plan::{LineRole, PinnedRole, StoreResult};
use crate::release::policy::LineVersion;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReleaseRun {
    pub op_id: String,
    pub actor: String,
    pub dry_run: bool,
    pub records: u32,
    pub version: Option<LineVersion>,
    pub policy_commit: Option<Oid>,
    pub remotes: Vec<String>,
    pub roles: Vec<LineRole>,
    pub starts: Vec<PinnedRole>,
    pub notes: Vec<String>,
    pub fetched: Vec<(String, Oid)>,
    pub missing: Vec<Oid>,
    pub guarded_remote: bool,
    pub stores: Vec<StoreResult>,
}
