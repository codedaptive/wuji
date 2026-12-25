use wuji_types::Oid;

use super::ReleaseStore;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Seen<'a> {
    pub id: &'a Oid,
    pub store: &'a ReleaseStore,
    pub branch: &'a str,
}
