use super::{ReleaseStore, StoreWrite};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreResult {
    pub store: ReleaseStore,
    pub write: StoreWrite,
    pub guarded: Vec<String>,
}
