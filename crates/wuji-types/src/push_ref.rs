use crate::{Oid, PushLease};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushRef {
    pub refname: String,
    pub new: Option<Oid>,
    pub lease: PushLease,
}
