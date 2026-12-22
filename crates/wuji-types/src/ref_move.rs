use crate::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefMove {
    pub refname: String,
    pub old: Option<Oid>,
    pub new: Oid,
}
