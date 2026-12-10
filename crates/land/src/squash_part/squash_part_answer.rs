//! SquashPartAnswer: what a squash of part of a zone did. A declaration only; tests/squash_part_zit exercises each
//! variant through squash_part_with_commit_hooks_settling.

use crate::squash::{Squash, SquashAnswer};
use gitio::Oid;
use oplog::ChangeId;
use std::path::PathBuf;

/// The answer of one squash_part_with_commit_hooks_settling. Only Squashed (as SquashAnswer::Made) and Reordered move a
/// ref.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SquashPartAnswer {
    /// The zone was not moved; the squash answered as squash_with_commit_hooks_settling answers.
    Squashed(SquashAnswer),
    /// The zone was put in a new order, from `zone_old` to `zone_new` (same tree), and a new squash commit made;
    /// one `land-squash-part` op moved both refs and the replay records.
    Reordered { squash: Squash, zone_old: Oid, zone_new: Oid },
    /// No zone commit carries this request's Wuji-Request; nothing moved.
    NotJoined { request: String },
    /// Fix: no squash at the squash ref, or the one there is in origin (published); nothing moved.
    NoSquashOut,
    /// The squash at the squash ref is a member of the landing in flight; nothing moved.
    Landing { commit: Oid, change_id: ChangeId },
    /// Fix: the zone holds the squash's Wuji-Squash-Of neither itself nor as its replay record; nothing moved.
    SourceNotInZone { squash_of: Oid },
    /// The zone holds a merge commit, which cannot be moved as one change; nothing moved.
    MergeInZone { commit: Oid },
    /// Replaying `commit` (its Wuji-Request `request`) onto the new order conflicted in `files`; nothing moved.
    ReorderConflicted { commit: Oid, request: Option<String>, files: Vec<PathBuf> },
    /// The new order's tip tree `found` is not the old tip's tree `expected`; nothing moved.
    ReorderMismatch { expected: Oid, found: Oid },
}
