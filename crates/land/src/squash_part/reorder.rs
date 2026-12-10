//! Reorder: a zone put in a new order, not yet on its branch. A declaration only; covered by
//! tests/squash_part_zit/reorder_cases.rs through squash_part_with_commit_hooks_settling and, for `settled`,
//! squash_part_reorders_with_settled_receipts through squash_part_with_commit_hooks_settling.

use gitio::Oid;
use join::MappedCommit;
use std::path::PathBuf;

/// `new_tip`: the new order's tip, with the old tip's tree at every path that did not settle. `mapped`: each
/// replayed commit and the commit standing for it, in replay order. `source`: P, the replay of the last taken
/// commit, the squash's source. `settled`: the receipt paths the replays settled to the running tip, each once, in
/// the order first settled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reorder {
    pub(crate) new_tip: Oid,
    pub(crate) mapped: Vec<MappedCommit>,
    pub(crate) source: Oid,
    pub(crate) settled: Vec<PathBuf>,
}
