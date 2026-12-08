//! lines: absorb's pure line work over stored bytes: the line diff, line origins, applying hunks. The bridge:
//! declares the module's files and re-exports their symbols.

mod apply_hunks;
mod line_diff;
mod line_hunk;
mod line_origins;
mod new_side;
mod split_lines;

pub(crate) use apply_hunks::apply_hunks;
pub(crate) use line_diff::line_diff;
pub(crate) use line_hunk::LineHunk;
pub(crate) use line_origins::line_origins;
pub(crate) use new_side::new_side;
pub(crate) use split_lines::split_lines;

#[cfg(test)]
#[path = "apply_hunks_tests.rs"]
mod apply_hunks_tests;
#[cfg(test)]
#[path = "line_diff_tests.rs"]
mod line_diff_tests;
#[cfg(test)]
#[path = "line_origins_tests.rs"]
mod line_origins_tests;
#[cfg(test)]
#[path = "new_side_tests.rs"]
mod new_side_tests;
