// codechi:test rit
use crate::fixture::{commit, repo, set_ref, tree};
use std::fs;

#[test]
fn worktree_remove_refuses_a_worktree_with_a_modules_folder() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("file", b"x\n")]), &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    let linked = r.path.join("linked");
    r.git.worktree_add(&linked, &base, Some("topic")).unwrap();
    r.git.worktree_fill(&linked).unwrap();
    let listed = gitio::git_path(&linked.canonicalize().unwrap());
    fs::create_dir(r.git.git_dir(&linked).unwrap().join("modules")).unwrap();

    let error = r.git.worktree_remove(&linked, false).unwrap_err();

    assert_eq!(error.code, Some(128));
    assert!(error.stderr.contains("working trees containing submodules cannot be moved or removed"), "{}", error.stderr);
    assert!(linked.is_dir());
    assert!(r.git.worktree_list().unwrap().iter().any(|entry| entry.path == listed));
}
