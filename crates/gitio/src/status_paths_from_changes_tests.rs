// codechi:test zit
use ccvcslib::WorkingCopyChanges;

use crate::status_paths_from_changes::status_paths_from_changes;
use wuji_types::StatusPaths;

#[test]
fn converts_working_copy_changes() {
    let cases = [
        ("empty", WorkingCopyChanges::default(), StatusPaths::default()),
        (
            "all lists retain their order",
            WorkingCopyChanges {
                changed: vec!["changed-z".into(), "changed-a".into()],
                untracked: vec!["untracked-z".into(), "untracked-a".into()],
                conflicted: vec!["conflicted-z".into(), "conflicted-a".into()],
            },
            StatusPaths {
                changed: vec!["changed-z".into(), "changed-a".into()],
                untracked: vec!["untracked-z".into(), "untracked-a".into()],
                conflicted: vec!["conflicted-z".into(), "conflicted-a".into()],
            },
        ),
    ];
    for (name, changes, expected) in cases {
        assert_eq!(status_paths_from_changes(changes), expected, "{name}");
    }
}
