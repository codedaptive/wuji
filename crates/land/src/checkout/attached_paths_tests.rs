use super::attached_paths;
use std::path::PathBuf;
use wuji_types::Worktree;

fn on(path: &str, branch: &str) -> Worktree {
    Worktree { path: path.into(), branch: Some(branch.into()), ..Worktree::default() }
}

#[test]
fn checked_out_attached_paths() {
    let main = "refs/heads/main";
    let mut failures = Vec::new();
    for (case, list, expected) in [
        ("attached on the branch", vec![on("/w/a", main)], vec!["/w/a"]),
        ("another branch", vec![on("/w/a", "refs/heads/topic")], vec![]),
        ("detached", vec![Worktree { path: "/w/a".into(), detached: true, ..Worktree::default() }], vec![]),
        ("bare", vec![Worktree { bare: true, ..on("/w/a", main) }], vec![]),
        ("prunable", vec![Worktree { prunable: true, ..on("/w/a", main) }], vec![]),
        ("two in list order", vec![on("/w/z", main), on("/w/a", main)], vec!["/w/z", "/w/a"]),
        ("the name is a prefix", vec![on("/w/a", "refs/heads/main-2")], vec![]),
    ] {
        let expected: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        let found = attached_paths(&list, "main");
        if found != expected {
            failures.push(format!("{case}: found {found:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
