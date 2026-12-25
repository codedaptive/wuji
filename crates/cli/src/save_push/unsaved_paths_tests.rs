use wuji_types::StatusPaths;
use super::unsaved_paths;

#[test]
fn unsaved_paths_combines_changed_and_untracked_in_order() {
    let rows = [
        ("empty", StatusPaths::default(), vec![]),
        ("ordered-deduplicated", StatusPaths {
            changed: vec!["z.txt".into(), "a.txt".into(), "same.txt".into()],
            untracked: vec!["same.txt".into(), "b.txt".into()],
            conflicted: vec!["conflict.txt".into()],
        }, vec!["a.txt", "b.txt", "same.txt", "z.txt"]),
    ];
    for (name, paths, expected) in rows {
        assert_eq!(unsaved_paths(&paths), expected, "{name}");
    }
}
