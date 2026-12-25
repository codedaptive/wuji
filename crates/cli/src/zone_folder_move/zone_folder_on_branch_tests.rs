// codechi:test rit
//! zone_folder_on_branch: which worktree of a list is a zone's folder.

use std::path::PathBuf;

use wuji_types::Worktree;

use super::zone_folder_on_branch;

fn worktree(path: &str, branch: Option<&str>, bare: bool, prunable: bool) -> Worktree {
    Worktree {
        path: PathBuf::from(path),
        branch: branch.map(str::to_string),
        bare,
        prunable,
        ..Worktree::default()
    }
}

#[test]
fn finds_the_first_live_worktree_on_the_zone_branch() {
    let rows: Vec<(&str, Vec<Worktree>, Option<&str>)> = vec![
        ("none", vec![worktree("/r/main", Some("refs/heads/main"), false, false)], None),
        (
            "one match",
            vec![
                worktree("/r/main", Some("refs/heads/main"), false, false),
                worktree("/r/cli", Some("refs/heads/zone/cli"), false, false),
            ],
            Some("/r/cli"),
        ),
        ("bare skipped", vec![worktree("/r/bare", Some("refs/heads/zone/cli"), true, false)], None),
        ("prunable skipped", vec![worktree("/r/gone", Some("refs/heads/zone/cli"), false, true)], None),
        (
            "another zone skipped",
            vec![
                worktree("/r/join", Some("refs/heads/zone/join"), false, false),
                worktree("/r/cli2", Some("refs/heads/zone/cli2"), false, false),
            ],
            None,
        ),
        (
            "two matches give the first",
            vec![
                worktree("/r/first", Some("refs/heads/zone/cli"), false, false),
                worktree("/r/second", Some("refs/heads/zone/cli"), false, false),
            ],
            Some("/r/first"),
        ),
    ];
    for (name, worktrees, expected) in rows {
        assert_eq!(zone_folder_on_branch(&worktrees, "cli"), expected.map(PathBuf::from), "row {name}");
    }
}
