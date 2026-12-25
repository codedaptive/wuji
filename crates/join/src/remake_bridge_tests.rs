use crate::remake_bridge::remake_bridge;
use crate::unit_tests::replay_commit_tests::{author, commit, tree, MESSAGE};
use git_memory::GitMemory;
use wuji_api::GitObjects;
use wuji_types::{CommitInfo, GitError, Person};

#[test]
fn remake_bridge_keeps_running_tree_ordered_partners_and_source_metadata_without_merging() {
    let git = GitMemory::new("repo");
    let first = commit(&git, &[], "first", &[]);
    let partner2 = commit(&git, &[], "partner2", &[]);
    let partner3 = commit(&git, &[], "partner3", &[]);
    let running = commit(&git, &[&first], "running", &[("x", "keep"), ("y", "also keep")]);
    let info = CommitInfo {
        tree: tree(&git, &[("x", "source")]),
        parents: vec![first, partner2.clone(), partner3.clone()],
        author: author("1700000000 +0530"),
        message: MESSAGE.into(),
    };
    git.fail_once("merge_tree", GitError::refusal(vec![], "unexpected merge"));
    let id = remake_bridge(&git, &running, &info).unwrap();
    assert_eq!(git.commit_info(&id).unwrap(), CommitInfo {
        tree: tree(&git, &[("x", "keep"), ("y", "also keep")]),
        parents: vec![running, partner2, partner3],
        author: Person {
            name: "Ana Núñez".into(),
            email: "ana@example.com".into(),
            date: Some("1700000000 +0530".into()),
        },
        message: "Fix the parser\n\nWuji-Change-Id: k3x9q2\nWuji-Zone: join\n".into(),
    });
}
