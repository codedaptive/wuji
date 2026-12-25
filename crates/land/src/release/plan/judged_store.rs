use super::{JudgedCopy, ReleaseStore};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct JudgedStore {
    pub store: ReleaseStore,
    pub copies: Vec<JudgedCopy>,
}
