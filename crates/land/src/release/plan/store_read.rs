use wuji_types::Oid;

use super::ReleaseStore;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StoreRead {
    pub store: ReleaseStore,
    pub ids: Vec<Option<Oid>>,
}
