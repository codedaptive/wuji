const CONTEXT: usize = 3;
type Line<'a> = (u8, &'a [u8]);

pub(crate) fn line_diff<'a>(before: &'a [u8], after: &'a [u8]) -> Vec<Vec<Line<'a>>> {
    let old: Vec<_> = before.split_inclusive(|&b| b == b'\n').collect();
    let new: Vec<_> = after.split_inclusive(|&b| b == b'\n').collect();
    let start = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let end = old[start..].iter().rev().zip(new[start..].iter().rev()).take_while(|(a, b)| a == b).count();
    let tail = old.len() - end;
    let mut lines = Vec::new();
    lines.extend(old[start.saturating_sub(CONTEXT)..start].iter().map(|&line| (b' ', line)));
    edits(&old[start..tail], &new[start..new.len() - end], &mut lines);
    lines.extend(old[tail..].iter().take(CONTEXT).map(|&line| (b' ', line)));

    let mut hunks = Vec::new();
    let mut window = 0..0;
    for (i, &(tag, _)) in lines.iter().enumerate() {
        if tag == b' ' {
            continue;
        }
        let start = i.saturating_sub(CONTEXT);
        if start > window.end {
            hunks.push(lines[window].to_vec());
            window = start..start;
        }
        window.end = (i + 1 + CONTEXT).min(lines.len());
    }
    if !window.is_empty() {
        hunks.push(lines[window].to_vec());
    }
    hunks
}

fn edits<'a>(old: &[&'a [u8]], new: &[&'a [u8]], lines: &mut Vec<Line<'a>>) {
    let mut lengths = vec![vec![0usize; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            lengths[i][j] = if old[i] == new[j] {
                1 + lengths[i + 1][j + 1]
            } else {
                lengths[i + 1][j].max(lengths[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < old.len() && j < new.len() {
        if old[i] == new[j] {
            lines.push((b' ', old[i]));
            i += 1;
            j += 1;
        } else if lengths[i + 1][j] >= lengths[i][j + 1] {
            lines.push((b'-', old[i]));
            i += 1;
        } else {
            lines.push((b'+', new[j]));
            j += 1;
        }
    }
    lines.extend(old[i..].iter().map(|&line| (b'-', line)));
    lines.extend(new[j..].iter().map(|&line| (b'+', line)));
}
