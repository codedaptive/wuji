//! new_side: a hunk named by the new version's lines, as a unified diff's new side names them. Covered by
//! new_side_tests.

use wuji_types::LineHunk;

/// `(start, count)` of `hunk` on the new side: a 1-based `start` when `count` is above 0; when `count` is 0, `start`
/// is the number of new lines before the hunk (the lines were deleted after line `start`).
pub(crate) fn new_side(hunk: &LineHunk) -> (usize, usize) {
    match hunk.new_count {
        0 => (hunk.new_start, 0),
        count => (hunk.new_start + 1, count),
    }
}
