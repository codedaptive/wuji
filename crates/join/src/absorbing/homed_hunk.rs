//! HomedHunk: a hunk of a fix with the own commit it folds into. A declaration only; the absorb ZITs in
//! crates/join/tests/absorb/ exercise it.

use super::lines::LineHunk;
use gitio::Oid;

/// A hunk of the line diff of T's version of `path` against the folder's, and `home`, the own commit the zone does
/// not hold that last made every line the hunk touches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HomedHunk {
    pub(crate) path: String,
    pub(crate) hunk: LineHunk,
    pub(crate) home: Oid,
}
