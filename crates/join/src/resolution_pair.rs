//! ResolutionPair: one remembered-resolutions store key a join's resolves wrote, with the blob it held before and the
//! blob written. No unit test of its own: a declaration only; encode_resolution_value_tests,
//! decode_resolution_value_tests, add_resolution_pair_tests and the join state tests exercise it.

use gitio::Oid;

/// `key` as the store names it; `before` the blob the key held before the join first wrote it (None: the store had
/// no entry for it); `after` the blob the join last wrote to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ResolutionPair {
    pub(crate) key: String,
    pub(crate) before: Option<Oid>,
    pub(crate) after: Oid,
}
