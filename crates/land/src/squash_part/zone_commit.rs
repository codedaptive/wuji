//! ZoneCommit: one commit of a zone between its merge base with origin and its tip. A declaration only;
//! taken_commits_tests exercises it.

use gitio::Oid;

/// The commit, its Wuji-Request (None: it has none) and whether it has more than one parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ZoneCommit {
    pub(crate) commit: Oid,
    pub(crate) request: Option<String>,
    pub(crate) merge: bool,
}
