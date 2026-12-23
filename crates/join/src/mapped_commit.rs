use wuji_types::Oid;

/// A commit of the replayed range and the zone commit standing for it after the replay: the running tip after it.
/// A commit dropped as empty maps to the running tip before it (onto when nothing before it was kept).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MappedCommit {
    /// The commit as it was in the range.
    pub source: Oid,
    /// The running tip after replaying `source`.
    pub replayed: Oid,
}
