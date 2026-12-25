// codechi:test zut
use wuji_types::{FolderError, Oid};

use super::checkout_resolve_move_refusal_report;

#[test]
fn a_checkouts_edits_in_the_way_after_a_resolve_name_the_parent_and_the_snapshot_that_keeps_them() {
    let commit = Oid::parse(&"4".repeat(40)).unwrap();
    let error = FolderError::MoveRefused { path: "/w/a".into(), paths: vec!["b.txt".into()] };
    let kept = ("refs/wuji/checkout-snap/work-a", &commit);
    let before = vec!["rebased: work-a moved".to_string()];
    let report = checkout_resolve_move_refusal_report(&error, "main", kept, before, None);
    assert_eq!(
        report.lines,
        [
            "rebased: work-a moved",
            "the folder could not move; edits on paths main changed stand in the way:",
            "  b.txt",
            "they are kept in refs/wuji/checkout-snap/work-a at 4444444444444444444444444444444444444444",
        ]
    );
    assert_eq!(report.owner.as_deref(), Some("this checkout's folder"));
    assert_eq!(report.next, "put those files back to the folder's version, then ccwuji join");
}
