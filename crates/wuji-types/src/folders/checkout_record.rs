use crate::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRecord {
    pub branch: String,
    pub parent: String,
    pub base: Oid,
    pub paths: Vec<String>,
    pub actor: String,
}
