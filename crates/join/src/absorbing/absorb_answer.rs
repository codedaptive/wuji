//! AbsorbAnswer: what an absorb did. A declaration only; the absorb ZITs in crates/join/tests/absorb/ exercise it.

use super::{Fold, Left};
use gitio::Oid;

/// The outcome of an absorb that was not refused by an error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbsorbAnswer {
    /// The request ref moved from its old tip `from` to the rewritten tip `to`. `folded` are the hunks that went
    /// into the request's own commits; `left` are the hunks and whole paths that stayed in the folder, each with why.
    Absorbed { from: Oid, to: Oid, folded: Vec<Fold>, left: Vec<Left> },
    /// No hunk kept a home: either none had one in an own commit the zone does not hold, or every homed hunk was
    /// left by a rewrite round (a conflict, or a home that would be emptied). No ref moved; a round may have written
    /// objects no ref names. `left` names every hunk and whole path with why.
    NothingToFold { left: Vec<Left> },
    /// `commit`, an own commit the zone does not hold, has more than one parent; nothing was read further and
    /// nothing moved.
    OwnMerge { commit: Oid },
    /// The rewritten tip's tree is not the old tip's tree with every folded hunk applied, at `paths`; a refusal,
    /// nothing moved.
    Mismatch { paths: Vec<String> },
}
