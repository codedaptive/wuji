// codechi:test zut
use super::replay_commit_tests::tree;
use crate::resolution::resolution_key_at::resolution_key_at;
use git_memory::GitMemory;
use std::path::Path;
use wuji_api::GitObjects;
use wuji_types::{GitError, Oid};

#[test]
fn keys_the_three_blobs_or_stops_at_the_first_side_without_one() {
    let git = GitMemory::new("repo");
    let path = "src/a.rs";
    let base = tree(&git, &[(path, "base")]);
    let ours = tree(&git, &[(path, "ours")]);
    let theirs = tree(&git, &[(path, "theirs")]);
    let empty = tree(&git, &[]);
    let folder = tree(&git, &[("src/a.rs/child", "nested")]);
    let invalid = Oid::parse(&"1".repeat(40)).unwrap();
    let key = format!("{}-{}-{}", git.write_blob(b"base").unwrap(),
        git.write_blob(b"ours").unwrap(), git.write_blob(b"theirs").unwrap());
    for (case, a, b, c, expected) in [
        ("full key", &base, &ours, &theirs, Some(key)),
        ("base missing", &empty, &invalid, &invalid, None),
        ("ours a folder", &base, &folder, &invalid, None),
    ] {
        assert_eq!(resolution_key_at(&git, a, b, c, Path::new(path)), Ok(expected), "{case}");
    }
    let failure = git.tree_entry(&invalid, Path::new(path)).unwrap_err();
    assert_eq!(resolution_key_at(&git, &base, &ours, &invalid, Path::new(path)), Err(failure), "theirs fails");
    let error = GitError::refusal(vec![], "bad object");
    git.fail_once("tree_entry_typed", error.clone());
    assert_eq!(resolution_key_at(&git, &base, &ours, &theirs, Path::new(path)), Err(error), "lookup fails");
}
