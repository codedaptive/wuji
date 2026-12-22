//! apply_hunks: an old version with some of its line diff's hunks applied. Covered by apply_hunks_tests.

use wuji_types::{split_lines, LineHunk};

/// `old`'s bytes with each of `hunks` applied: its old lines replaced by its new lines from `new`. `hunks` is a
/// subset of `line_diff(old, new)`, in order; the lines of hunks left out stay as `old` has them.
pub(crate) fn apply_hunks(old: &[u8], new: &[u8], hunks: &[LineHunk]) -> Vec<u8> {
    let old_lines = split_lines(old);
    let new_lines = split_lines(new);
    let mut out = Vec::with_capacity(old.len());
    let mut at = 0;
    for hunk in hunks {
        out.extend(old_lines[at..hunk.old_start].concat());
        out.extend(new_lines[hunk.new_start..hunk.new_start + hunk.new_count].concat());
        at = hunk.old_start + hunk.old_count;
    }
    out.extend(old_lines[at..].concat());
    out
}
