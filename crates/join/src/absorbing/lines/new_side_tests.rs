// codechi:test zit
use super::new_side;
use wuji_types::LineHunk;

macro_rules! side_cases {
    ($( $name:ident: ($old_start:expr, $old_count:expr, $new_start:expr, $new_count:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let hunk = LineHunk { old_start: $old_start, old_count: $old_count, new_start: $new_start, new_count: $new_count };
            assert_eq!(new_side(&hunk), $expected);
        })+
    };
}

side_cases! {
    new_side_replace: (1, 1, 1, 1, (2, 1)),
    new_side_insertion: (1, 0, 1, 2, (2, 2)),
    new_side_deletion_at_top: (0, 2, 0, 0, (0, 0)),
    new_side_deletion_in_middle: (2, 1, 2, 0, (2, 0)),
}
