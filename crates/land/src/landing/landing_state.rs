use crate::landing::LandingMember;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LandingState {
    pub origin_at_start: Oid,
    pub earlier: Vec<LandingMember>,
    pub newest: LandingMember,
    pub pending: Option<Oid>,
}
