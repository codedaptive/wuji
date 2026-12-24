use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRequest {
    pub name: String,
    pub base: Oid,
    pub tip: Oid,
}
