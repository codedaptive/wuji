// codechi:test rit
use wuji_api::{GitFolder, GitRepo};
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::fs;
use testkit::raw_git;

#[test]
fn worktree_list_keeps_a_locked_entry_through_prune() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("file", b"x\n")]), &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let (linked, control) = (r.path.join("linked"), r.path.join("control"));
    r.git.worktree_add(&linked, &base, None).unwrap();
    r.git.worktree_add(&control, &base, None).unwrap();
    let linked_listed = wuji_types::git_path(&linked.canonicalize().unwrap());
    let control_listed = wuji_types::git_path(&control.canonicalize().unwrap());
    fs::write(r.git.git_dir(&linked).unwrap().join("locked"), "ccwuji folder\n").unwrap();
    fs::rename(&linked, r.path.join("renamed")).unwrap();
    fs::rename(&control, r.path.join("control-renamed")).unwrap();

    raw_git(&r.path, &["worktree", "prune"], &raw_opts());

    let list = r.git.worktree_list().unwrap();
    let kept = list.iter().find(|entry| entry.path == linked_listed);
    assert!(kept.is_some_and(|entry| entry.prunable), "{list:?}");
    assert!(list.iter().all(|entry| entry.path != control_listed), "{list:?}");
}
