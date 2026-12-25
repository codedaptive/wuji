// codechi:test zit
use crate::support::{blob, formatter, tree_names, write, Fixture};
use snapshot::Snapshot;
use system_memory::Answer;
use wuji_api::SnapshotOps;
use wuji_types::{FormatterResult, RefusedFile};

#[test]
fn snapshot_folder_formatted_matches_free_function_with_runner_and_exclusions() {
    let actual_fixture = Fixture::new(&[]);
    let expected_fixture = Fixture::new(&[]);
    for f in [&actual_fixture, &expected_fixture] {
        write(f, "root.txt", b"changed\n");
        write(f, "gen/ignored", b"skip");
        write(f, "large", b"12345");
    }
    let extra = ["gen".to_owned()];
    let f = &actual_fixture;
    let run = formatter(f, Answer::Exited { code: Some(0), stderr: vec![] });
    let ops = Snapshot::new(f.git, &f.log, &*f.files, &*f.files);
    let actual = ops.snapshot_folder_formatted(&f.target, &extra, 4, Some(&run)).unwrap();
    let f = &expected_fixture;
    let run = formatter(f, Answer::Exited { code: Some(0), stderr: vec![] });
    let expected = snapshot::snapshot_folder_formatted(
        f.git, &f.log, &*f.files, &*f.files, &f.target, &extra, 4, Some(&run),
    ).unwrap();
    assert_eq!(actual, expected);
    assert!(actual.written);
    assert_eq!(actual.refused, vec![RefusedFile { path: "large".into(), size: 5, cap: 4 }]);
    let formatted = actual.formatted.as_ref().unwrap();
    assert_eq!(formatted.result, FormatterResult::Formatted);
    assert_eq!(formatted.paths, vec![std::path::PathBuf::from("root.txt")]);
    assert_eq!(actual_fixture.files.calls().len(), 1);
    assert_eq!(tree_names(&actual_fixture, &actual.tree), ["root.txt"]);
    assert_eq!(blob(&actual_fixture, &actual.tree, "root.txt"), b"changed\n");
}
