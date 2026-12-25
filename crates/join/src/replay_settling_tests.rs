// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::replay_settling;
use git_memory::GitMemory;
use system_memory::Memory;
use std::path::Path;
use wuji_api::{FileSystem, GitObjects};
use wuji_types::{GitError, JoinError, Receipts};

#[test]
fn native_replay_failure_is_propagated() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let tip = commit(&git, &[&base], "tip", &[("file", "value")]);
    set_ref(&git, "refs/heads/topic", &tip);
    let error = GitError::refusal(vec![], "native replay failed");
    git.fail_once("replay", error.clone());
    let result = replay_settling(
        &git, &Memory::new(), &base, "refs/heads/topic", &base, &Receipts(&|_| false),
    );
    assert_eq!(result, Err(JoinError::Git(error)));
}

#[test]
fn remembered_blob_tree_failure_is_propagated() {
    let git = GitMemory::new("/repo");
    let base = commit(&git, &[], "base", &[("file", "base")]);
    let onto = commit(&git, &[&base], "onto", &[("file", "ours")]);
    let tip = commit(&git, &[&base], "tip", &[("file", "theirs")]);
    set_ref(&git, "refs/heads/topic", &tip);
    let a = git.write_blob(b"base").unwrap();
    let b = git.write_blob(b"ours").unwrap();
    let c = git.write_blob(b"theirs").unwrap();
    let resolved = git.write_blob(b"resolved").unwrap();
    let fs = Memory::new();
    let dir = Path::new("/repo/.git/wuji/resolutions");
    fs.create_dir_all(dir).unwrap();
    fs.write_whole(&dir.join(format!("{a}-{b}-{c}")), format!("{resolved}\n").as_bytes()).unwrap();
    let error = GitError::refusal(vec![], "cannot build remembered tree");
    git.fail_once("tree_with_blobs", error.clone());
    let result = replay_settling(&git, &fs, &base, "refs/heads/topic", &onto, &Receipts(&|_| false));
    assert_eq!(result, Err(JoinError::Git(error)));
}
