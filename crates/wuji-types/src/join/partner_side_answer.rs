use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartnerSide {
    pub tip: Oid,
    pub as_zone: Option<String>,
}
