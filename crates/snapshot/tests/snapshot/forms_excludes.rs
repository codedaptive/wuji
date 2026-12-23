// codechi:test rit
use crate::support::{argv, blob, formatter, read_file, remove, tree_names, write, Fixture};
use snapshot::{folder_saved_state, snapshot_folder, snapshot_folder_formatted, FormatterResult, RefusedFile};
use std::{path::PathBuf, time::Duration};
use system_memory::RunCall;
use wuji_api::GitFolder;
use wuji_types::{ChildExit, Oid};

const CAP: u64 = 7;

fn exclusion_fixture() -> Fixture {
    let f = Fixture::new(&[("replace/child", b"old child\n")]);
    remove(&f, "replace");
    for path in ["target/out", "node_modules/out", ".build/out", "gen/out"] {
        write(&f, path, b"out");
    }
    for path in ["keep/gen", "keep/target", "targets/ok", "gen2/ok", "sub/big.bin", "big1.bin"] {
        write(&f, path, b"keep");
    }
    for path in ["big.bin", "big[1].bin", "replace"] {
        write(&f, path, b"12345678");
    }
    f
}

fn assert_exclusions(f: &Fixture, tree: &Oid, refused: &[RefusedFile]) {
    assert_eq!(refused, [
        RefusedFile { path: PathBuf::from("big.bin"), size: 8, cap: 7 },
        RefusedFile { path: PathBuf::from("big[1].bin"), size: 8, cap: 7 },
        RefusedFile { path: PathBuf::from("replace"), size: 8, cap: 7 },
    ]);
    assert_eq!(tree_names(f, tree), [
        "big1.bin", "gen2/ok", "keep/gen", "keep/target", "root.txt", "sub/big.bin", "targets/ok",
    ]);
    for path in ["big1.bin", "gen2/ok", "keep/gen", "keep/target", "sub/big.bin", "targets/ok"] {
        assert_eq!(blob(f, tree, path), b"keep", "{path}");
    }
}

#[test]
fn snapshot_folder_excludes_folder_names_and_exact_refused_paths_without_touching_the_index() {
    let f = exclusion_fixture();
    let before = f.git.index_tree(&f.top).unwrap();
    let outcome = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &["gen".into()], CAP).unwrap();
    assert!(outcome.written);
    assert_exclusions(&f, &outcome.tree, &outcome.refused);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), before);
}

#[test]
fn folder_saved_state_uses_the_same_excludes_and_reports_refusals_before_and_after_a_snapshot() {
    let f = exclusion_fixture();
    let excludes = ["gen".to_owned()];
    let before = folder_saved_state(f.git, &*f.files, &f.target, &excludes, CAP).unwrap();
    assert!(!before.saved);
    assert_exclusions(&f, &before.tree, &before.refused);
    let outcome = snapshot_folder(f.git, &f.log, &*f.files, &f.target, &excludes, CAP).unwrap();
    let after = folder_saved_state(f.git, &*f.files, &f.target, &excludes, CAP).unwrap();
    assert!(after.saved);
    assert_eq!(before.tree, outcome.tree);
    assert_eq!(after.tree, outcome.tree);
    assert_exclusions(&f, &after.tree, &after.refused);
}

#[test]
fn snapshot_folder_formatted_formats_changes_but_not_excluded_folder_files() {
    let f = Fixture::new(&[]);
    write(&f, "root.txt", b"change\n");
    write(&f, "gen/secret", b"excluded\n");
    let run = formatter(&f, ChildExit::Exited { code: Some(0), stderr: vec![] });
    let files = &*f.files;
    let outcome = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &["gen".into()], 64, Some(&run)).unwrap();
    assert!(outcome.written);
    let formatted = outcome.formatted.unwrap();
    assert_eq!(formatted.result, FormatterResult::Formatted);
    assert_eq!(formatted.paths, vec![PathBuf::from("root.txt")]);
    assert_eq!(files.calls(), vec![RunCall {
        program: PathBuf::from("/wuji-fixture/bin/format"),
        argv: argv(&["literal $(touch unexpected)", "--", "root.txt"]),
        folder: f.top.clone(),
        limit: Duration::from_secs(60),
    }]);
    assert_eq!(blob(&f, &outcome.tree, "root.txt"), b"change\n");
    assert_eq!(tree_names(&f, &outcome.tree), ["root.txt"]);
    assert_eq!(read_file(&f, "gen/secret"), Some(b"excluded\n".to_vec()));
}
