//! line_diff: join's own pure line diff, Myers's O(ND) greedy algorithm (Myers 1986) with backtracking. Covered by
//! line_diff_tests.
//!
//! Diagonal k = x - y is stored at index i = k + off, with off = n + m + 1, so every index stays a usize; a point's
//! y is then x + off - i. V holds `None` for a diagonal no path reaches inside the n by m grid.

use super::{split_lines, LineHunk};

/// The hunks that turn `old` into `new`, in order: the runs of changed lines of a shortest edit script, lines
/// compared byte-exact with their `\n`. Consecutive deletions and insertions with no common line between them form
/// one hunk. Equal inputs have no hunks.
pub(crate) fn line_diff(old: &[u8], new: &[u8]) -> Vec<LineHunk> {
    let a = split_lines(old);
    let b = split_lines(new);
    let (deleted, inserted) = edits(a.len(), b.len(), &forward(&a, &b));
    hunks(&deleted, &inserted)
}

/// Myers's forward pass: V as it stood before each d, up to the d whose path reaches (n, m).
fn forward(a: &[&[u8]], b: &[&[u8]]) -> Vec<Vec<Option<usize>>> {
    let (n, m) = (a.len(), b.len());
    let off = n + m + 1;
    let mut v = vec![None; 2 * off + 1];
    let mut trace = Vec::new();
    for d in 0..=n + m {
        trace.push(v.clone());
        for i in (off - d..=off + d).step_by(2) {
            let start = match d {
                0 => Some(0),
                _ => predecessor(&v, d, i, off, n, m).map(|(p, x)| if p < i { x + 1 } else { x }),
            };
            v[i] = start.map(|x| x + snake(a, b, x, x + off - i));
            if v[i].is_some_and(|x| x == n && x + off - i == m) {
                return trace;
            }
        }
    }
    trace
}

/// How many lines match from `a[x]` and `b[y]` on: the snake followed after each edit.
fn snake(a: &[&[u8]], b: &[&[u8]], x: usize, y: usize) -> usize {
    a[x..].iter().zip(&b[y..]).take_while(|(old, new)| old == new).count()
}

/// The diagonal index a d-path on diagonal `i` comes from, and that (d - 1)-path's x. It moves down (an insertion)
/// from i + 1 when only that move stays in the grid, or when both do and i - 1's x is smaller than i + 1's; else
/// right (a deletion) from i - 1. `None` when neither move stays in the grid.
fn predecessor(v: &[Option<usize>], d: usize, i: usize, off: usize, n: usize, m: usize) -> Option<(usize, usize)> {
    let down = v[i + 1].filter(|&x| i < off + d && x + off < m + i + 1);
    let right = v[i - 1].filter(|&x| i + d > off && x < n);
    match (down, right) {
        (Some(down_x), Some(right_x)) if right_x < down_x => Some((i + 1, down_x)),
        (_, Some(right_x)) => Some((i - 1, right_x)),
        (Some(down_x), None) => Some((i + 1, down_x)),
        (None, None) => None,
    }
}

/// Backtracks the forward pass from (n, m): which old lines the script deletes and which new lines it inserts.
fn edits(n: usize, m: usize, trace: &[Vec<Option<usize>>]) -> (Vec<bool>, Vec<bool>) {
    let off = n + m + 1;
    let mut deleted = vec![false; n];
    let mut inserted = vec![false; m];
    let (mut x, mut y) = (n, m);
    for d in (1..trace.len()).rev() {
        let i = x + off - y;
        let Some((p, px)) = predecessor(&trace[d], d, i, off, n, m) else {
            break;
        };
        let py = px + off - p;
        if p > i {
            inserted[py] = true;
        } else {
            deleted[px] = true;
        }
        (x, y) = (px, py);
    }
    (deleted, inserted)
}

/// The runs of deleted and inserted lines, each run one hunk.
fn hunks(deleted: &[bool], inserted: &[bool]) -> Vec<LineHunk> {
    let mut out = Vec::new();
    let (mut x, mut y) = (0, 0);
    while x < deleted.len() || y < inserted.len() {
        let (old_start, new_start) = (x, y);
        x += deleted[x..].iter().take_while(|&&gone| gone).count();
        y += inserted[y..].iter().take_while(|&&added| added).count();
        if (x, y) == (old_start, new_start) {
            (x, y) = (x + 1, y + 1);
            continue;
        }
        out.push(LineHunk { old_start, old_count: x - old_start, new_start, new_count: y - new_start });
    }
    out
}
