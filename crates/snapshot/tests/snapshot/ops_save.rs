// codechi:test rit
use crate::support::{blob, move_branch, tree_names, write, Fixture};
use snapshot::Snapshot;
use wuji_api::{GitObjects, SnapshotOps};
use wuji_types::{RefusedFile, SaveRule, SavedChange, SavedPath};

#[test]
fn save_matches_free_function_with_exclusions_cap_and_named_rule() {
    let actual_fixture = Fixture::new(&[]);
    let expected_fixture = Fixture::new(&[]);
    for f in [&actual_fixture, &expected_fixture] {
        let tree = f.git.tree_of(&f.head).unwrap();
        move_branch(f, &tree, "base\n\nWuji-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n");
        write(f, "root.txt", b"changed\n");
        write(f, "gen/ignored", b"skip");
        write(f, "large", b"12345");
        write(f, "other", b"ok");
    }
    let extra = ["gen".to_owned()];
    let rule = SaveRule { named: vec!["root.txt".into()], ..SaveRule::default() };
    let f = &actual_fixture;
    let ops = Snapshot::new(f.git, &f.log, &*f.files, &*f.files);
    let actual = ops.save(&f.target, "Save changes", &extra, 4, &rule).unwrap();
    let f = &expected_fixture;
    let expected = snapshot::save(f.git, &f.log, &*f.files, &f.target, "Save changes", &extra, 4, &rule).unwrap();
    assert_eq!(actual, expected);
    assert!(actual.written);
    assert_eq!(actual.saved, vec![SavedPath { path: "root.txt".into(), change: SavedChange::Modified }]);
    assert_eq!(actual.refused, vec![RefusedFile { path: "large".into(), size: 5, cap: 4 }]);
    assert_eq!(tree_names(&actual_fixture, &actual.tree), ["other", "root.txt"]);
    assert_eq!(blob(&actual_fixture, &actual.tree, "root.txt"), b"changed\n");
}
