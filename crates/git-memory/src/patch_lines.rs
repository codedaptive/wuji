use wuji_types::{line_diff, split_lines};

const CONTEXT: usize = 3;
type Line<'a> = (u8, &'a [u8]);

pub(crate) fn patch_lines<'a>(before: &'a [u8], after: &'a [u8]) -> Vec<Vec<Line<'a>>> {
    let old = split_lines(before);
    let new = split_lines(after);
    let hunks = line_diff(before, after);
    let mut lines = Vec::new();
    let mut old_pos = 0;
    for hunk in hunks {
        lines.extend(old[old_pos..hunk.old_start].iter().map(|&line| (b' ', line)));
        lines.extend(old[hunk.old_start..hunk.old_start + hunk.old_count].iter().map(|&line| (b'-', line)));
        lines.extend(new[hunk.new_start..hunk.new_start + hunk.new_count].iter().map(|&line| (b'+', line)));
        old_pos = hunk.old_start + hunk.old_count;
    }
    lines.extend(old[old_pos..].iter().map(|&line| (b' ', line)));

    let mut hunks = Vec::new();
    let mut window = 0..0;
    for (i, &(tag, _)) in lines.iter().enumerate() {
        if tag == b' ' {
            continue;
        }
        let start = i.saturating_sub(CONTEXT);
        if start > window.end {
            if !window.is_empty() {
                hunks.push(lines[window].to_vec());
            }
            window = start..start;
        }
        window.end = (i + 1 + CONTEXT).min(lines.len());
    }
    if !window.is_empty() {
        hunks.push(lines[window].to_vec());
    }
    hunks
}
