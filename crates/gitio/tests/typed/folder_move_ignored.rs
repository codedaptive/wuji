// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::fs;
use testkit::raw_git;
use wuji_types::FolderMoveOutcome;

#[test]
fn folder_move_replaces_an_ignored_obstruction() {
    let r = repo();
    let old = tree(&r.git, &[("keep", b"base\n")]);
    let new = tree(&r.git, &[("keep", b"base\n"), ("build/out", b"new\n")]);
    let base = commit(&r.git, &old, &[], "old\n");
    set_ref(&r.git, "refs/heads/main", &base);
    raw_git(&r.path, &["checkout", "--force", "main"], &raw_opts());
    fs::create_dir_all(r.path.join(".git/info")).unwrap();
    fs::write(r.path.join(".git/info/exclude"), b"build/\n").unwrap();
    fs::create_dir(r.path.join("build")).unwrap();
    fs::write(r.path.join("build/out"), b"mine\n").unwrap();
    fs::write(r.path.join("build/cache"), b"cache\n").unwrap();

    let outcome = r.git.folder_move_with_receipts(&r.path, &old, &new, &|_| false);

    assert_eq!(outcome.unwrap(), FolderMoveOutcome::Moved);
    assert_eq!(fs::read(r.path.join("build/out")).unwrap(), b"new\n");
    assert_eq!(fs::read(r.path.join("build/cache")).unwrap(), b"cache\n");
    let index = raw_git(&r.path, &["write-tree"], &raw_opts());
    assert_eq!(std::str::from_utf8(&index.stdout).unwrap().trim(), new.as_str());
    let head = raw_git(&r.path, &["rev-parse", "HEAD"], &raw_opts());
    assert_eq!(std::str::from_utf8(&head.stdout).unwrap().trim(), base.as_str());
}
