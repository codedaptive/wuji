use crate::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RequestPartner {
    pub zone: String,
    pub request: Option<String>,
    pub tip: Oid,
}
