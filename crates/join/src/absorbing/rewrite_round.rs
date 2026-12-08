//! RewriteRound: what one round of absorb's rewrite gave. A declaration only; the absorb ZITs in
//! crates/join/tests/absorb/ exercise it through absorb_rewrite.

use gitio::Oid;

/// One rewrite round of the request's own commits with a set of hunks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RewriteRound {
    /// Every hunk folded: `tip` is the rewritten tip, and `into` pairs each home commit with its rewritten id.
    Done { tip: Oid, into: Vec<(Oid, Oid)> },
    /// A step failed: `hunks` are the indexes, into the hunks the round was given, of those to leave in the folder
    /// before the next round; never empty. `emptied` is true when a home replayed empty, false when a fold or a
    /// replay conflicted.
    Drop { hunks: Vec<usize>, emptied: bool },
}
