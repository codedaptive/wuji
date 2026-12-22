//! line_origins: which version last made each line of a file. Covered by line_origins_tests.

use wuji_types::{line_diff, split_lines, LineHunk};

/// The origin of each line of the last of `versions` (of `base` when there are none). `base`'s lines have `None`;
/// each version, diffed against the one before it (`base` for the first), gives the lines it inserts its own `C`
/// and keeps the origin of every line it leaves unchanged. The caller passes the commits of a first-parent line,
/// oldest first, so the version before each is its first parent's; a missing version is passed as empty bytes.
pub(crate) fn line_origins<C: Clone>(base: &[u8], versions: &[(C, Vec<u8>)]) -> Vec<Option<C>> {
    let mut origins = vec![None; split_lines(base).len()];
    let mut before = base;
    for (commit, after) in versions {
        origins = carry(&origins, &line_diff(before, after), commit);
        before = after;
    }
    origins
}

/// The origins after `hunks`: the new lines of each hunk take `commit`, every other line keeps its origin.
fn carry<C: Clone>(origins: &[Option<C>], hunks: &[LineHunk], commit: &C) -> Vec<Option<C>> {
    let mut out = Vec::with_capacity(origins.len());
    let mut at = 0;
    for hunk in hunks {
        out.extend_from_slice(&origins[at..hunk.old_start]);
        out.extend(std::iter::repeat_n(Some(commit.clone()), hunk.new_count));
        at = hunk.old_start + hunk.old_count;
    }
    out.extend_from_slice(&origins[at..]);
    out
}
