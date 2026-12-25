use wuji_types::StatusPaths;
use super::unsaved_paths;

#[test]
fn unsaved_paths_combines_changed_and_untracked_in_order() {
    let rows = [
        ("empty", StatusPaths::default(), vec![], vec![]),
        ("ordered-deduplicated", StatusPaths {
            changed: vec!["z.txt".into(), "a.txt".into(), "same.txt".into()],
            untracked: vec!["same.txt".into(), "b.txt".into()],
            conflicted: vec!["conflict.txt".into()],
        }, vec![], vec!["a.txt", "b.txt", "same.txt", "z.txt"]),
        ("built-in folders left out", StatusPaths {
            changed: vec!["target/keep.txt".into(), "src/a.rs".into()],
            untracked: vec!["node_modules/x/y.js".into(), "notes.txt".into()],
            conflicted: vec![],
        }, vec![], vec!["notes.txt", "src/a.rs"]),
        ("configured folder left out", StatusPaths {
            changed: vec!["out/b.bin".into(), "a.txt".into()],
            untracked: vec![],
            conflicted: vec![],
        }, vec!["out".to_string()], vec!["a.txt"]),
    ];
    for (name, paths, excludes, expected) in rows {
        assert_eq!(unsaved_paths(&paths, &excludes), expected, "{name}");
    }
}
