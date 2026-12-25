// codechi:test zut
use crate::test_files::TestFiles;
use wuji_api::GitObjects;
use wuji_types::{MergeTreeOutcome::{Clean, Conflicted}, TreeEntryKind::{ExecutableFile, File}};

#[test]
fn merge_files() {
    let (git, _) = TestFiles::repo();
    let tree = |kind, bytes: &[u8]| {
        git.tree_of_entries(&[("run".into(), kind, git.write_blob(bytes).unwrap())]).unwrap()
    };
    let base = tree(File, b"base");
    let executable = tree(ExecutableFile, b"base");
    let edited = tree(File, b"edited");
    for (case, ours, theirs, expected) in [
        ("mode only", &base, &executable, Clean(executable.clone())),
        ("unchanged", &base, &base, Clean(base.clone())),
        ("content against mode", &edited, &executable, Conflicted { tree: edited.clone(), files: vec!["run".into()] }),
    ] {
        assert_eq!(git.lock().merge_files(Some(&base), ours, theirs).unwrap(), expected, "{case}");
    }
}
