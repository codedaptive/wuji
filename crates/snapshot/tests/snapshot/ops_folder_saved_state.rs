// codechi:test zit
use crate::support::{blob, tree_names, write, Fixture};
use snapshot::Snapshot;
use wuji_api::SnapshotOps;
use wuji_types::RefusedFile;

#[test]
fn folder_saved_state_matches_free_function_with_exclusions_and_cap() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"changed\n");
    write(&f, "gen/ignored", b"skip");
    write(&f, "large", b"12345");
    let extra = ["gen".to_owned()];
    let ops = Snapshot::new(f.git, &f.log, &*f.files, &*f.files);
    let actual = ops.folder_saved_state(&f.target, &extra, 4).unwrap();
    let expected = snapshot::folder_saved_state(f.git, &*f.files, &f.target, &extra, 4).unwrap();
    assert_eq!(actual, expected);
    assert!(!actual.saved);
    assert_eq!(actual.refused, vec![RefusedFile { path: "large".into(), size: 5, cap: 4 }]);
    assert_eq!(tree_names(&f, &actual.tree), ["root.txt"]);
    assert_eq!(blob(&f, &actual.tree, "root.txt"), b"changed\n");
}
