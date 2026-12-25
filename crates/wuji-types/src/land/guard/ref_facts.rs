use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefFacts {
    pub refname: String,
    pub resolved: Option<Oid>,
    pub packed: Option<Oid>,
}
