// codechi:test zut
use std::path::PathBuf;

use super::FolderError;

#[test]
fn partly_removed_names_the_path_and_every_entry_left() {
    let rows = [
        (
            "one entry",
            vec![".git"],
            "/wt/a was partly removed: git removed its worktree entry and left .git",
        ),
        (
            "three entries",
            vec![".git", "build", "src/held.lock"],
            "/wt/a was partly removed: git removed its worktree entry and left .git, build, src/held.lock",
        ),
    ];
    for (row, left, expected) in rows {
        let err = FolderError::PartlyRemoved {
            path: PathBuf::from("/wt/a"),
            left: left.into_iter().map(PathBuf::from).collect(),
        };
        assert_eq!(err.to_string(), expected, "{row}");
    }
}

#[test]
fn partly_removed_with_nothing_left_says_it_could_not_be_listed() {
    let err = FolderError::PartlyRemoved {
        path: PathBuf::from("/wt/a"),
        left: vec![],
    };
    assert_eq!(
        err.to_string(),
        "/wt/a was partly removed: git removed its worktree entry, and what it left there could not be listed"
    );
}
