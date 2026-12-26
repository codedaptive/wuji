use wuji_types::LineHunk;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HomedHunk {
    pub(crate) path: String,
    pub(crate) hunk: LineHunk,
    pub(crate) home: Oid,
}
