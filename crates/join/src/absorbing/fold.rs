//! Fold: one hunk absorb folded into an own commit. A declaration only; the absorb ZITs in
//! crates/join/tests/absorb/ exercise it.

use gitio::Oid;

/// A hunk of `path` named by the folder's lines, as a unified diff's new side names them: `count` lines from line
/// `start`, or, when `count` is 0, lines deleted after line `start`. `commit` is the own commit it went to and
/// `into` that commit's rewritten id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fold {
    pub path: String,
    pub start: usize,
    pub count: usize,
    pub commit: Oid,
    pub into: Oid,
}
