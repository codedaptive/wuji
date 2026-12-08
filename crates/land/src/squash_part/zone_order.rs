//! ZoneOrder: where a squash of part of a zone starts and which commits it replays. A declaration only;
//! decide_order_tests exercises it.

/// Indexes into the zone's commits. `kept`: how many leading commits are all taken and stay where they are (Ck is
/// `kept - 1`; 0 means base). `replay`: the commits to replay onto Ck in the new order, empty when the zone is not
/// moved. `last_taken`: the last taken commit, None when none is taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ZoneOrder {
    pub(crate) kept: usize,
    pub(crate) replay: Vec<usize>,
    pub(crate) last_taken: Option<usize>,
}
