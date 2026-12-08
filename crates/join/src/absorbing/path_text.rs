//! PathText: the two versions of a path absorb folds hunks into. A declaration only; the absorb ZITs in
//! crates/join/tests/absorb/ exercise it.

/// `path`'s bytes as stored in T (the request tip) and in the folder's snapshot tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PathText {
    pub(crate) path: String,
    pub(crate) t: Vec<u8>,
    pub(crate) folder: Vec<u8>,
}
