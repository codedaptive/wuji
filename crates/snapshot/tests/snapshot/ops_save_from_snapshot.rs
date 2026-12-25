// codechi:test rit
use crate::support::{blob, move_branch, write, Fixture};
use snapshot::Snapshot;
use wuji_api::{GitObjects, GitRefs, SnapshotOps};
use wuji_types::{SaveRule, SavedChange, SavedPath, DEFAULT_SIZE_CAP};

#[test]
fn save_from_snapshot_matches_free_function_for_captured_work() {
    let actual_fixture = Fixture::new(&[]);
    let expected_fixture = Fixture::new(&[]);
    for f in [&actual_fixture, &expected_fixture] {
        let tree = f.git.tree_of(&f.head).unwrap();
        move_branch(f, &tree, "base\n\nWuji-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nWuji-Request: request-17\nWuji-Zone: snapshot-zone\n");
        write(f, "root.txt", b"captured\n");
        write(f, "other", b"other\n");
    }
    let rule = SaveRule { named: vec!["root.txt".into()], ..SaveRule::default() };
    let f = &actual_fixture;
    let built_on = f.git.rev_parse("HEAD").unwrap().unwrap();
    let snap = snapshot::snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(f, "root.txt", b"later\n");
    let ops = Snapshot::new(f.git, &f.log, &*f.files, &*f.files);
    let actual = ops.save_from_snapshot(&f.target, "Save captured", &built_on, snap, &rule).unwrap();
    let f = &expected_fixture;
    let built_on = f.git.rev_parse("HEAD").unwrap().unwrap();
    let snap = snapshot::snapshot_folder(f.git, &f.log, &*f.files, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(f, "root.txt", b"later\n");
    let expected = snapshot::save_from_snapshot(f.git, &f.log, &f.target, "Save captured", &built_on, snap, &rule).unwrap();
    assert_eq!(actual, expected);
    assert!(actual.outcome.written);
    assert_eq!(actual.outcome.saved, vec![SavedPath { path: "root.txt".into(), change: SavedChange::Modified }]);
    assert_eq!(blob(&actual_fixture, &actual.outcome.tree, "root.txt"), b"captured\n");
}
