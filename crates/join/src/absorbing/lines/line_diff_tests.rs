// codechi:test zit
use super::{line_diff, split_lines, LineHunk};

fn hunk(old_start: usize, old_count: usize, new_start: usize, new_count: usize) -> LineHunk {
    LineHunk { old_start, old_count, new_start, new_count }
}

macro_rules! split_cases {
    ($( $name:ident: ($bytes:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let expected: Vec<&[u8]> = $expected.iter().map(|line: &&str| line.as_bytes()).collect();
            assert_eq!(split_lines($bytes.as_bytes()), expected);
        })+
    };
}

split_cases! {
    split_lines_empty_has_no_lines: ("", Vec::<&str>::new()),
    split_lines_keeps_each_newline: ("a\nb\n", ["a\n", "b\n"]),
    split_lines_last_without_newline: ("a\nb", ["a\n", "b"]),
    split_lines_blank_line: ("a\n\n", ["a\n", "\n"]),
}

macro_rules! diff_cases {
    ($( $name:ident: ($old:expr, $new:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            assert_eq!(line_diff($old.as_bytes(), $new.as_bytes()), $expected);
        })+
    };
}

diff_cases! {
    line_diff_equal: ("a\nb\n", "a\nb\n", vec![]),
    line_diff_both_empty: ("", "", vec![]),
    line_diff_empty_to_lines: ("", "a\nb\n", vec![hunk(0, 0, 0, 2)]),
    line_diff_lines_to_empty: ("a\nb\n", "", vec![hunk(0, 2, 0, 0)]),
    line_diff_middle_line_replaced: ("a\nb\nc\n", "a\nX\nc\n", vec![hunk(1, 1, 1, 1)]),
    line_diff_insertion_between_lines: ("a\nc\n", "a\nb\nc\n", vec![hunk(1, 0, 1, 1)]),
    line_diff_deletion: ("a\nb\nc\n", "a\nc\n", vec![hunk(1, 1, 1, 0)]),
    line_diff_two_hunks: ("a\nb\nc\nd\ne\n", "a\nB\nc\nd\nE\n", vec![hunk(1, 1, 1, 1), hunk(4, 1, 4, 1)]),
    line_diff_last_line_gains_newline: ("a\nb", "a\nb\n", vec![hunk(1, 1, 1, 1)]),
    line_diff_last_line_loses_newline: ("a\nb\n", "a\nb", vec![hunk(1, 1, 1, 1)]),
    line_diff_replace_and_insert_join: ("a\nb\nc\n", "a\nX\nY\nc\n", vec![hunk(1, 1, 1, 2)]),
    // Myers's paper example ABCABBA -> CBABAC: a shortest script of 5 edits (-A -B C +B A B -B A +C).
    line_diff_shortest_script: (
        "a\nb\nc\na\nb\nb\na\n",
        "c\nb\na\nb\na\nc\n",
        vec![hunk(0, 2, 0, 0), hunk(3, 0, 1, 1), hunk(5, 1, 4, 0), hunk(7, 0, 5, 1)]
    ),
}
