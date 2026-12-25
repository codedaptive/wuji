use wuji_types::{Oid, Squash};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NewSquash {
    pub(crate) refname: String,
    pub(crate) prior: Option<Oid>,
    pub(crate) squash: Squash,
}
