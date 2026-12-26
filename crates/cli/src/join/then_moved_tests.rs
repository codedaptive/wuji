// codechi:test zut
use super::then_moved::then_moved;

#[test]
fn then_moved_cases() {
    let cases = [
        (None, ""),
        (
            Some("refs/heads/req/core/fix-1 moved as the work was saved first"),
            "; refs/heads/req/core/fix-1 moved as the work was saved first",
        ),
    ];
    for (moved, expected) in cases {
        assert_eq!(then_moved(moved), expected, "case {moved:?}");
    }
}
