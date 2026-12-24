use crate::landing::OpenPushIntent;
use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LandingStatus {
    pub change_id: ChangeId,
    pub zone: String,
    pub squash: Oid,
    pub origin_at_start: Oid,
    pub integration: Oid,
    pub resolution: Option<Oid>,
    pub open_push: Option<OpenPushIntent>,
}
