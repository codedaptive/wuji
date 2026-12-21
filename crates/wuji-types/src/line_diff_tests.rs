// codechi:test zut
use crate::LineHunk;

fn hunk(old_start: usize, old_count: usize, new_start: usize, new_count: usize) -> LineHunk {
    LineHunk { old_start, old_count, new_start, new_count }
}

#[test]
fn line_diff() {
    let cases = [
        ("equal", "a\nb\n", "a\nb\n", vec![]),
        ("both_empty", "", "", vec![]),
        ("empty_to_lines", "", "a\nb\n", vec![hunk(0, 0, 0, 2)]),
        ("lines_to_empty", "a\nb\n", "", vec![hunk(0, 2, 0, 0)]),
        ("middle_line_replaced", "a\nb\nc\n", "a\nX\nc\n", vec![hunk(1, 1, 1, 1)]),
        ("insertion_between_lines", "a\nc\n", "a\nb\nc\n", vec![hunk(1, 0, 1, 1)]),
        ("deletion", "a\nb\nc\n", "a\nc\n", vec![hunk(1, 1, 1, 0)]),
        ("two_hunks", "a\nb\nc\nd\ne\n", "a\nB\nc\nd\nE\n", vec![hunk(1, 1, 1, 1), hunk(4, 1, 4, 1)]),
        ("last_line_gains_newline", "a\nb", "a\nb\n", vec![hunk(1, 1, 1, 1)]),
        ("last_line_loses_newline", "a\nb\n", "a\nb", vec![hunk(1, 1, 1, 1)]),
        ("replace_and_insert_join", "a\nb\nc\n", "a\nX\nY\nc\n", vec![hunk(1, 1, 1, 2)]),
        (
            "shortest_script",
            "a\nb\nc\na\nb\nb\na\n",
            "c\nb\na\nb\na\nc\n",
            vec![hunk(0, 2, 0, 0), hunk(3, 0, 1, 1), hunk(5, 1, 4, 0), hunk(7, 0, 5, 1)],
        ),
    ];
    for (name, old, new, expected) in cases {
        assert_eq!(crate::line_diff(old.as_bytes(), new.as_bytes()), expected, "{name}");
    }
}
