//! Reorder: a zone put in a new order, not yet on its branch. A declaration only; covered by
//! tests/squash_part_zit/reorder_cases.rs through squash_part_with_commit_hooks.

use gitio::Oid;
use join::MappedCommit;

/// `new_tip`: the new order's tip, with the old tip's tree. `mapped`: each replayed commit and the commit standing
/// for it, in replay order. `source`: P, the replay of the last taken commit, the squash's source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reorder {
    pub(crate) new_tip: Oid,
    pub(crate) mapped: Vec<MappedCommit>,
    pub(crate) source: Oid,
}
