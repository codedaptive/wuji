use crate::landing::Resolution;
use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LandingMember {
    pub change_id: ChangeId,
    pub zone: String,
    pub request: Option<String>,
    pub squash: Oid,
    pub integration: Oid,
    pub resolution: Option<Resolution>,
}
