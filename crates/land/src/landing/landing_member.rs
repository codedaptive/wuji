use crate::landing::Resolution;
use gitio::Oid;
use oplog::ChangeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LandingMember {
    pub change_id: ChangeId,
    pub zone: String,
    pub request: Option<String>,
    pub squash: Oid,
    pub integration: Oid,
    pub resolution: Option<Resolution>,
}
