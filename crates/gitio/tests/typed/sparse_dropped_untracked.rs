// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use std::{fs, path::PathBuf};

#[test]
fn sparse_set_keeps_an_untracked_file_under_a_dropped_path() {
    let r = repo();
    let tree = tree(&r.git, &[
        ("top", b"top\n"),
        ("kit/dependency/d", b"d\n"),
        ("kit/zone/z", b"z\n"),
    ]);
    let base = commit(&r.git, &tree, &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let linked = r.path.join("linked");
    r.git.worktree_add(&linked, &base, Some("topic")).unwrap();
    r.git.worktree_fill(&linked).unwrap();
    r.git.sparse_set(&linked, &["kit/dependency".into(), "kit/zone".into()]).unwrap();
    let untracked = linked.join("kit/dependency/untracked");
    fs::write(&untracked, b"mine\n").unwrap();

    r.git.sparse_set(&linked, &["kit/zone".into()]).unwrap();

    assert_eq!(fs::read(untracked).unwrap(), b"mine\n");
    assert!(!linked.join("kit/dependency/d").try_exists().unwrap());
    assert_eq!(fs::read(linked.join("kit/zone/z")).unwrap(), b"z\n");
    assert_eq!(r.git.sparse_list(&linked).unwrap(), [PathBuf::from("kit/zone")]);
}
