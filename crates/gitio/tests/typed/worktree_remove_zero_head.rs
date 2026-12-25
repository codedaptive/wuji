// codechi:test rit
use wuji_api::{GitFolder, GitRepo};
use crate::fixture::{commit, repo, set_ref, tree};
use std::fs;

#[test]
fn worktree_remove_takes_a_worktree_with_a_zero_admin_head() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("file", b"x\n")]), &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let linked = r.path.join("linked");
    r.git.worktree_add(&linked, &base, Some("topic")).unwrap();
    let listed = wuji_types::git_path(&linked.canonicalize().unwrap());
    fs::write(r.git.git_dir(&linked).unwrap().join("HEAD"), "0000000000000000000000000000000000000000\n").unwrap();

    let removed = r.git.worktree_remove(&linked, true);

    assert!(removed.is_ok(), "{removed:?}");
    assert!(!linked.exists());
    assert!(r.git.worktree_list().unwrap().iter().all(|entry| entry.path != listed));
}
