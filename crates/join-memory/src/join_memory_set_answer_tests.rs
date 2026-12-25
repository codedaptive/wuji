// codechi:test zut
use crate::test_git::{oid::oid, test_git};
use crate::{JoinMemory, JoinMemoryAnswer};
use std::path::{Path, PathBuf};
use wuji_api::JoinOps;
use wuji_types::MarkedFile;

fn marked(path: &str, line: usize) -> Vec<MarkedFile> {
    vec![MarkedFile { path: path.into(), lines: vec![line] }]
}

#[test]
fn set_answer() {
    let git = test_git();
    let join = JoinMemory::new(&git);
    let written = (vec![PathBuf::from("w.txt")], Vec::new(), Vec::new());
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(marked("first.txt", 1))));
    join.set_answer(JoinMemoryAnswer::WriteConflictedFiles(Ok(written.clone())));
    join.set_answer(JoinMemoryAnswer::ReadMarkedFiles(Ok(marked("second.txt", 2))));
    let folder = Path::new("folder");
    assert_eq!(join.read_marked_files(folder, &[]).unwrap(), marked("first.txt", 1), "first set");
    assert_eq!(join.read_marked_files(folder, &[]).unwrap(), marked("second.txt", 2), "second set");
    assert_eq!(join.write_conflicted_files(folder, &oid("a"), Vec::new()).unwrap(), written, "other method");
}
