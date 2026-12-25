use crate::Partner;
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestBase {
    pub base: Oid,
    pub partners: Vec<Partner>,
}
