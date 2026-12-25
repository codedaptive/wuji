// codechi:test zut
use super::replay_commit_tests::commit;
use crate::replay_mapped_continued_settling;
use wuji_types::{JoinError, Receipts};
use git_memory::GitMemory;

#[test]
fn conflicted_merge_commit_is_rejected() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let other = commit(&git, &[], "other", &[]);
    let merge = commit(&git, &[&onto, &other], "merge", &[]);
    let result = replay_mapped_continued_settling(
        &git, &onto, &merge, &onto, &onto, &[], &Receipts(&|_| false),
    );
    assert_eq!(result, Err(JoinError::MergeCommit(merge)));
}
