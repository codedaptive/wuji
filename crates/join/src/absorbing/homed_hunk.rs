use wuji_types::LineHunk;
use wuji_types::Oid;

/// A hunk of the line diff of T's version of `path` against the folder's, and `home`, the own commit the zone does
/// not hold that last made every line the hunk touches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HomedHunk {
    pub(crate) path: String,
    pub(crate) hunk: LineHunk,
    pub(crate) home: Oid,
}
