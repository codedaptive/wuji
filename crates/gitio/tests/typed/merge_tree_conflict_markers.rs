// codechi:test zit
use wuji_api::{GitHistory, GitObjects};
use crate::fixture::{commit, repo, tree};
use std::path::{Path, PathBuf};
use wuji_types::MergeTreeOutcome;

#[test]
fn merge_tree_conflict_markers() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("a", b"base\n")]), &[], "base\n");
    let left = commit(&r.git, &tree(&r.git, &[("a", b"left\n")]), std::slice::from_ref(&base), "left\n");
    let right = commit(&r.git, &tree(&r.git, &[("a", b"right\n")]), std::slice::from_ref(&base), "right\n");
    let MergeTreeOutcome::Conflicted { tree, files } = r.git.merge_tree(&base, Some(&base), &left, &right).unwrap() else {
        panic!("expected conflict");
    };
    assert_eq!(files, vec![PathBuf::from("a")]);
    let blob = r.git.tree_entry(&tree, Path::new("a")).unwrap().unwrap();
    let bytes = r.git.object_bytes(&[blob]).unwrap();
    let text = std::str::from_utf8(&bytes[0]).unwrap();
    let lines: Vec<_> = text.lines().collect();
    let start = lines.iter().position(|line| line.starts_with("<<<<<<< ")).unwrap();
    let left = lines.iter().position(|line| *line == "left").unwrap();
    let middle = lines.iter().position(|line| *line == "=======").unwrap();
    let right = lines.iter().position(|line| *line == "right").unwrap();
    let end = lines.iter().position(|line| line.starts_with(">>>>>>> ")).unwrap();
    assert!(start < left && left < middle && middle < right && right < end);
}
