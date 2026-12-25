use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partner {
    pub zone: String,
    pub request: Option<String>,
    pub tip: Oid,
}
