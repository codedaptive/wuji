//! Plan: what absorb_plan read of a fix. A declaration only; the absorb ZITs in crates/join/tests/absorb/ exercise
//! it through absorb_plan.

use wuji_types::Left;
use super::{HomedHunk, PathText};

/// `texts`: both versions of each path with at least one homed hunk. `hunks`: every hunk with a home, in path order
/// and then line order. `left`: every whole path and hunk that stays in the folder, with why, in the same order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Plan {
    pub(crate) texts: Vec<PathText>,
    pub(crate) hunks: Vec<HomedHunk>,
    pub(crate) left: Vec<Left>,
}
