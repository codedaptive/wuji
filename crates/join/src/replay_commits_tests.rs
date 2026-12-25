// codechi:test zut
use super::replay_commit_tests::commit;
use crate::remembering::Remembering;
use crate::replay_commits::replay_commits;
use wuji_types::{MappedReplay, Receipts, ReplayResult};
use git_memory::GitMemory;
use system_memory::Memory;

#[test]
fn an_empty_list_is_clean_at_start() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let start = commit(&git, &[&onto], "start", &[("x", "prior")]);
    let result = replay_commits(&git, &onto, &start, &[], Remembering::On(&Memory::new()), &Receipts(&|_| false)).unwrap();
    assert_eq!(result.answer, MappedReplay { result: ReplayResult::Clean(start), mapped: vec![] });
    assert!(result.settled.is_empty());
}
