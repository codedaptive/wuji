// codechi:test zut
use super::cut_partner_side_tests::set_ref;
use super::replay_commit_tests::commit;
use crate::replay_mapped_in::replay_mapped_in;
use crate::{JoinError, MappedReplay, Receipts, ReplayResult};
use git_memory::GitMemory;
use wuji_types::{GitError, Oid};

const TIP: &str = "refs/heads/topic";

#[test]
fn missing_onto_is_refused_before_missing_tip() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let missing = Oid::parse(&"3".repeat(40)).unwrap();
    let result = replay_mapped_in(&git, &base, TIP, &missing, &Receipts(&|_| false));
    assert_eq!(result, Err(JoinError::OntoMissing(missing)));
}

#[test]
fn missing_tip_is_refused_with_its_ref_name_before_the_rev_list() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[]);
    let result = replay_mapped_in(&git, &base, TIP, &onto, &Receipts(&|_| false));
    assert_eq!(result, Err(JoinError::TipMissing(TIP.into())));
}

#[test]
fn an_empty_range_is_clean_at_onto_with_no_entries_and_never_asks_for_git_replay() {
    let git = GitMemory::new("repo");
    let base = commit(&git, &[], "base", &[]);
    let onto = commit(&git, &[&base], "onto", &[]);
    set_ref(&git, TIP, &base);
    git.fail_once("replay", GitError::refusal(vec![], "unexpected replay"));
    let result = replay_mapped_in(&git, &base, TIP, &onto, &Receipts(&|_| false)).unwrap();
    assert_eq!(result.answer, MappedReplay { result: ReplayResult::Clean(onto), mapped: vec![] });
}
