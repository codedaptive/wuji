use wuji_types::Oid;

use crate::release::plan::ReleaseStore;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundCopy {
    pub store: ReleaseStore,
    pub id: Option<Oid>,
    pub holds_record: Option<bool>,
}
