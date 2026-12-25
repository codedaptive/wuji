// codechi:test zit
use wuji_api::{GitHistory, GitObjects};
use crate::fixture::{commit, repo, tree};
use std::path::Path;
use wuji_types::MergeTreeOutcome;

#[test]
fn merge_tree_line_merge_different_lines() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("f", b"base first\n2\n3\n4\n5\n6\n7\nbase last\n")]), &[], "base\n");
    let ours = commit(&r.git, &tree(&r.git, &[("f", b"first change\n2\n3\n4\n5\n6\n7\nbase last\n")]),
        std::slice::from_ref(&base), "ours\n");
    let theirs = commit(&r.git, &tree(&r.git, &[("f", b"base first\n2\n3\n4\n5\n6\nsecond change\nbase last\n")]),
        std::slice::from_ref(&base), "theirs\n");
    let MergeTreeOutcome::Clean(tree) = r.git.merge_tree(&base, Some(&base), &ours, &theirs).unwrap() else {
        panic!("expected clean merge");
    };
    let blob = r.git.tree_entry(&tree, Path::new("f")).unwrap().unwrap();
    assert_eq!(r.git.object_bytes(&[blob]).unwrap(), vec![b"first change\n2\n3\n4\n5\n6\nsecond change\nbase last\n".to_vec()]);
}
