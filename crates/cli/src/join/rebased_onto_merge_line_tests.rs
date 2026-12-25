// codechi:test zut
use wuji_types::Oid;

use super::rebased_onto_merge_line;

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn rebased_onto_merge_line_cases() {
    let cases = [
        (
            None,
            "rebased: refs/heads/req/core/fix-1 moved from 1111111111111111111111111111111111111111 to \
             2222222222222222222222222222222222222222, replayed onto a new merge \
             4444444444444444444444444444444444444444 of the zone with its partners; the folder moved with it",
        ),
        (
            Some("refs/heads/req/core/fix-1 moved as the work was saved first"),
            "rebased: refs/heads/req/core/fix-1 moved from 1111111111111111111111111111111111111111 to \
             2222222222222222222222222222222222222222, replayed onto a new merge \
             4444444444444444444444444444444444444444 of the zone with its partners; the folder moved with it; \
             refs/heads/req/core/fix-1 moved as the work was saved first",
        ),
    ];
    for (moved, expected) in cases {
        let line = rebased_onto_merge_line(
            "refs/heads/req/core/fix-1",
            &oid("1111111111111111111111111111111111111111"),
            &oid("2222222222222222222222222222222222222222"),
            &oid("4444444444444444444444444444444444444444"),
            moved,
        );
        assert_eq!(line, expected, "case {moved:?}");
    }
}
