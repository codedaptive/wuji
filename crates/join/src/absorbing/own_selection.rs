//! OwnSelection: which of a request's own commits absorb may fold into. A declaration only; the absorb ZITs in
//! crates/join/tests/absorb/ exercise it through own_commits.

use gitio::Oid;

/// The own commits of a request (T's first-parent line back to base), as own_commits reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum OwnSelection {
    /// The first own commit the zone tip does not hold that has more than one parent; nothing was read past it.
    Merge(Oid),
    /// `all`: every own commit, oldest first. `rewritable`: those the zone tip does not hold, in the same order.
    Commits { all: Vec<Oid>, rewritable: Vec<Oid> },
}
