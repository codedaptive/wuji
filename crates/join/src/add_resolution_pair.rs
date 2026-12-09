//! add_resolution_pair: one store key a resolve round writes, added to its join's list of pairs.
//! add_resolution_pair_tests covers a new key with and without a before, a listed key written again, and the order.

use crate::resolution_pair::ResolutionPair;
use gitio::Oid;

/// A key `list` already names keeps its position and its first before, and takes `after`; `before` is not called.
/// A key it does not name is pushed at the end with `before()` and `after`.
/// Why the first before is kept: undo puts the key back to what it held before the join first wrote it.
pub(crate) fn add_resolution_pair(
    list: &mut Vec<ResolutionPair>,
    key: &str,
    after: &Oid,
    before: impl FnOnce() -> Option<Oid>,
) {
    match list.iter_mut().find(|pair| pair.key == key) {
        Some(pair) => pair.after = after.clone(),
        None => list.push(ResolutionPair { key: key.to_string(), before: before(), after: after.clone() }),
    }
}
