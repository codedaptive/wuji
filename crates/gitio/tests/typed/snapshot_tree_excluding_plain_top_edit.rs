// codechi:test zit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::fs;
use testkit::raw_git;

#[test]
fn snapshot_tree_excluding_plain_top_edit() {
    let r = repo();
    let base = commit(&r.git, &tree(&r.git, &[("a", b"base\n"), ("dir/b", b"b\n")]), &[], "base\n");
    set_ref(&r.git, "refs/heads/main", &base);
    raw_git(&r.path, &["checkout", "--force", "main"], &raw_opts());
    fs::write(r.path.join("a"), b"changed\n").unwrap();
    let expected = tree(&r.git, &[("a", b"changed\n"), ("dir/b", b"b\n")]);
    assert_eq!(r.git.snapshot_tree_excluding(&base, &[]).unwrap(), expected);
}
