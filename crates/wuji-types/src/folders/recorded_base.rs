use crate::Oid;

use super::RequestPartner;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedBase {
    pub base: Oid,
    pub partners: Vec<RequestPartner>,
}
