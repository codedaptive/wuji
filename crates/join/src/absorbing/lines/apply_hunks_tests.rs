// codechi:test zit
use super::apply_hunks;
use wuji_types::LineHunk;

fn hunk(old_start: usize, old_count: usize, new_start: usize, new_count: usize) -> LineHunk {
    LineHunk { old_start, old_count, new_start, new_count }
}

macro_rules! apply_cases {
    ($( $name:ident: ($old:expr, $new:expr, $hunks:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let hunks: Vec<LineHunk> = $hunks;
            assert_eq!(apply_hunks($old.as_bytes(), $new.as_bytes(), &hunks), $expected.as_bytes());
        })+
    };
}

apply_cases! {
    apply_hunks_none_is_old: ("a\nb\nc\n", "a\nB\nc\n", vec![], "a\nb\nc\n"),
    apply_hunks_all_is_new: ("a\nb\nc\nd\n", "a\nB\nc\nD\n", vec![hunk(1, 1, 1, 1), hunk(3, 1, 3, 1)], "a\nB\nc\nD\n"),
    apply_hunks_first_of_two: ("a\nb\nc\nd\n", "a\nB\nc\nD\n", vec![hunk(1, 1, 1, 1)], "a\nB\nc\nd\n"),
    apply_hunks_second_of_two: ("a\nb\nc\nd\n", "a\nB\nc\nD\n", vec![hunk(3, 1, 3, 1)], "a\nb\nc\nD\n"),
    apply_hunks_deletion: ("a\nb\nc\n", "a\nc\n", vec![hunk(1, 1, 1, 0)], "a\nc\n"),
    apply_hunks_insertion_at_end: ("a\n", "a\nb\n", vec![hunk(1, 0, 1, 1)], "a\nb\n"),
    apply_hunks_last_line_without_newline: ("a\nb", "a\nB", vec![hunk(1, 1, 1, 1)], "a\nB"),
    apply_hunks_last_line_gains_newline: ("a\nb", "a\nb\n", vec![hunk(1, 1, 1, 1)], "a\nb\n"),
}
