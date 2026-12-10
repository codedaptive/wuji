//! LandingTarget: the commit a landing moves integration to, or the conflicted merge that stops it. A bare type; the
//! landing_zit tests a_squash_on_origin_fast_forwards_integration_to_the_squash,
//! a_squash_behind_a_moved_origin_lands_as_a_merge_commit and a_conflicting_squash_moves_nothing_and_writes_no_state
//! exercise each variant through land_batch_checked_settling.

use gitio::Oid;
use std::path::PathBuf;

/// Commit: the squash itself (fast-forward) or the merge commit just written. Conflicted: the squash does not
/// merge into integration and no commit was written; `tree` is the conflicted merge's tree merge-tree wrote, with
/// the receipt paths settled, and `files` the files still conflicting, in merge-tree's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LandingTarget {
    Commit(Oid),
    Conflicted { tree: Oid, files: Vec<PathBuf> },
}
