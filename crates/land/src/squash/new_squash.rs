use crate::squash::Squash;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NewSquash {
    pub(crate) refname: String,
    pub(crate) prior: Option<Oid>,
    pub(crate) squash: Squash,
}
