// codechi:test rit
use crate::support::{blob, tree_names, write, Fixture};
use snapshot::Snapshot;
use wuji_api::SnapshotOps;
use wuji_types::RefusedFile;

#[test]
fn snapshot_folder_matches_free_function_with_exclusions_and_cap() {
    let actual_fixture = Fixture::new(&[]);
    let expected_fixture = Fixture::new(&[]);
    for f in [&actual_fixture, &expected_fixture] {
        write(f, "root.txt", b"changed\n");
        write(f, "gen/ignored", b"skip");
        write(f, "large", b"12345");
    }
    let extra = ["gen".to_owned()];
    let f = &actual_fixture;
    let ops = Snapshot::new(f.git, &f.log, &*f.files, &*f.files);
    let actual = ops.snapshot_folder(&f.target, &extra, 4).unwrap();
    let f = &expected_fixture;
    let expected = snapshot::snapshot_folder(f.git, &f.log, &*f.files, &f.target, &extra, 4).unwrap();
    assert_eq!(actual, expected);
    assert!(actual.written);
    assert_eq!(actual.refused, vec![RefusedFile { path: "large".into(), size: 5, cap: 4 }]);
    assert_eq!(tree_names(&actual_fixture, &actual.tree), ["root.txt"]);
    assert_eq!(blob(&actual_fixture, &actual.tree, "root.txt"), b"changed\n");
}
