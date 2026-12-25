// codechi:test rit
use crate::support::{tree_of, Fixture};
use snapshot::Snapshot;
use wuji_api::SnapshotOps;
use wuji_types::{SavedChange, SavedPath};

#[test]
fn saved_paths_matches_free_function_in_head_to_tree_direction() {
    let f = Fixture::new(&[]);
    let head_tree = tree_of(&f, &[("deleted", b"old"), ("modified", b"old")]);
    let tree = tree_of(&f, &[("added", b"new"), ("modified", b"new")]);
    let ops = Snapshot::new(f.git, &f.log, &*f.files, &*f.files);
    let actual = ops.saved_paths(&head_tree, &tree).unwrap();
    let expected = snapshot::saved_paths(f.git, &head_tree, &tree).unwrap();
    assert_eq!(actual, expected);
    assert_eq!(actual, vec![
        SavedPath { path: "added".into(), change: SavedChange::Added },
        SavedPath { path: "deleted".into(), change: SavedChange::Deleted },
        SavedPath { path: "modified".into(), change: SavedChange::Modified },
    ]);
}
