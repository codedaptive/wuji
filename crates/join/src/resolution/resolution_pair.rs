use wuji_types::Oid;

/// `key` as the store names it; `before` the blob the key held before the join first wrote it (None: the store had
/// no entry for it); `after` the blob the join last wrote to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolutionPair {
    pub(crate) key: String,
    pub(crate) before: Option<Oid>,
    pub(crate) after: Oid,
}
