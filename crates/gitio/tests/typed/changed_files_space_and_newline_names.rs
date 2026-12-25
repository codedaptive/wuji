// codechi:test zit
use wuji_api::GitHistory;
use crate::fixture::{commit, repo, tree};
use std::path::PathBuf;

#[test]
fn changed_files_space_and_newline_names() {
    let r = repo();
    let a = commit(&r.git, &tree(&r.git, &[("old\nname", b"moved\n"), ("keep", b"k\n")]), &[], "a\n");
    let b = commit(&r.git, &tree(&r.git, &[("new name", b"moved\n"), ("keep", b"k\n")]),
        std::slice::from_ref(&a), "b\n");
    assert_eq!(r.git.changed_files(&a, &b).unwrap(), vec![PathBuf::from("new name"), PathBuf::from("old\nname")]);
}
