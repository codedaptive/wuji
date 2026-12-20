use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefUpdate {
    pub refname: String,
    pub new: Oid,
    pub old: Option<Oid>,
}
