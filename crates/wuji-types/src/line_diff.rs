use crate::{split_lines, LineHunk};

pub fn line_diff(old: &[u8], new: &[u8]) -> Vec<LineHunk> {
    let a = split_lines(old);
    let b = split_lines(new);
    let (deleted, inserted) = edits(a.len(), b.len(), &forward(&a, &b));
    hunks(&deleted, &inserted)
}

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

fn snake(a: &[&[u8]], b: &[&[u8]], x: usize, y: usize) -> usize {
    a[x..].iter().zip(&b[y..]).take_while(|(old, new)| old == new).count()
}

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
