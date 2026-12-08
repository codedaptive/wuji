//! LineHunk: one hunk of a line diff. A declaration only; line_diff_tests exercises it.

/// A run of changed lines between an old and a new version: lines `old_start..old_start + old_count` of the old
/// version become lines `new_start..new_start + new_count` of the new one. Indexes are 0-based line positions. A
/// count of 0 means no lines on that side: the hunk sits before line `old_start` (or `new_start`) of that version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineHunk {
    pub(crate) old_start: usize,
    pub(crate) old_count: usize,
    pub(crate) new_start: usize,
    pub(crate) new_count: usize,
}
