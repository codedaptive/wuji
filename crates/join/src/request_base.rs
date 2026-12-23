use crate::partner::Partner;
use wuji_types::Oid;

/// A request's base and the partners it was made with (the folder record's base and partners), in the record's
/// order. With no partners, `base` is a plain zone commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestBase {
    pub base: Oid,
    pub partners: Vec<Partner>,
}
