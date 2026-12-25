use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joining {
    pub zone: String,
    pub request: String,
    pub zone_tip: Oid,
}
