use crate::{split_lines, LineHunk};

type State = Vec<Option<usize>>;

pub fn line_diff(old: &[u8], new: &[u8]) -> Vec<LineHunk> {
    let a = split_lines(old);
    let b = split_lines(new);
    let total = a.len() + b.len();
    let mut spacing = 1;
    while spacing < total.div_ceil(spacing) {
        spacing += 1;
    }
    let mut v = vec![None; 2 * total + 3];
    let (distance, checkpoints) = forward(&a, &b, &mut v, spacing);
    if distance == 0 {
        return Vec::new();
    }
    let (deleted, inserted) = edits(&a, &b, &mut v, spacing, distance, checkpoints);
    hunks(&deleted, &inserted)
}

fn reachable(off: usize, d: usize) -> std::ops::Range<usize> {
    match d {
        0 => off..off,
        _ => off + 1 - d..off + d,
    }
}

fn forward(a: &[&[u8]], b: &[&[u8]], v: &mut [Option<usize>], spacing: usize) -> (usize, Vec<State>) {
    let off = a.len() + b.len() + 1;
    let mut checkpoints = Vec::new();
    for d in 0..off {
        if d % spacing == 0 {
            checkpoints.push(v[reachable(off, d)].to_vec());
        }
        if step(a, b, v, d) {
            return (d, checkpoints);
        }
    }
    (off - 1, checkpoints)
}

fn step(a: &[&[u8]], b: &[&[u8]], v: &mut [Option<usize>], d: usize) -> bool {
    let (n, m) = (a.len(), b.len());
    let off = n + m + 1;
    for i in (off - d..=off + d).step_by(2) {
        let start = match d {
            0 => Some(0),
            _ => predecessor(|j| v[j], d, i, off, n, m).map(|(p, x)| if p < i { x + 1 } else { x }),
        };
        v[i] = start.map(|x| x + snake(a, b, x, x + off - i));
        if v[i].is_some_and(|x| x == n && x + off - i == m) {
            return true;
        }
    }
    false
}

fn snake(a: &[&[u8]], b: &[&[u8]], x: usize, y: usize) -> usize {
    a[x..].iter().zip(&b[y..]).take_while(|(old, new)| old == new).count()
}

fn predecessor(
    get: impl Fn(usize) -> Option<usize>, d: usize, i: usize, off: usize, n: usize, m: usize,
) -> Option<(usize, usize)> {
    let down = (i < off + d).then(|| get(i + 1)).flatten().filter(|&x| x + off < m + i + 1);
    let right = (i + d > off).then(|| get(i - 1)).flatten().filter(|&x| x < n);
    match (down, right) {
        (Some(down_x), Some(right_x)) if right_x < down_x => Some((i + 1, down_x)),
        (_, Some(right_x)) => Some((i - 1, right_x)),
        (Some(down_x), None) => Some((i + 1, down_x)),
        (None, None) => None,
    }
}

fn edits(
    a: &[&[u8]], b: &[&[u8]], v: &mut [Option<usize>], spacing: usize, distance: usize, checkpoints: Vec<State>,
) -> (Vec<bool>, Vec<bool>) {
    let (n, m) = (a.len(), b.len());
    let off = n + m + 1;
    let mut deleted = vec![false; n];
    let mut inserted = vec![false; m];
    let (mut x, mut y) = (n, m);
    for (index, checkpoint) in checkpoints.into_iter().enumerate().rev() {
        let c = index * spacing;
        v.fill(None);
        v[reachable(off, c)].copy_from_slice(&checkpoint);
        let mut segment = vec![checkpoint];
        for d in c..distance.min(c + spacing - 1) {
            step(a, b, v, d);
            segment.push(v[reachable(off, d + 1)].to_vec());
        }
        for d in (c.max(1)..c + segment.len()).rev() {
            let i = x + off - y;
            let first = reachable(off, d).start;
            let Some((p, px)) = predecessor(|j| segment[d - c][j - first], d, i, off, n, m) else {
                return (deleted, inserted);
            };
            let py = px + off - p;
            if p > i {
                inserted[py] = true;
            } else {
                deleted[px] = true;
            }
            (x, y) = (px, py);
        }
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
