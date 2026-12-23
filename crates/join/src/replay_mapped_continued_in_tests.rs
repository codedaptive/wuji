// codechi:test zut
use super::replay_commit_tests::commit;
use crate::replay_mapped_continued_in::replay_mapped_continued_in;
use crate::{JoinError, MappedCommit, MappedReplay, Receipts, ReplayResult};
use git_memory::GitMemory;
use wuji_types::Oid;

#[test]
fn maps_the_conflicted_commit_to_where_the_replay_goes_on_then_the_remaining() {
    let git = GitMemory::new("repo");
    let onto = commit(&git, &[], "onto", &[]);
    let tip = commit(&git, &[&onto], "tip", &[("x", "ours")]);
    let source = commit(&git, &[&onto], "source", &[("x", "theirs")]);
    let resolved = commit(&git, &[&tip], "resolved", &[("x", "fixed")]);
    let emptied = commit(&git, &[&tip], "resolved", &[("x", "ours")]);
    let next = commit(&git, &[&source], "next", &[("x", "theirs"), ("y", "new")]);
    let new = commit(&git, &[&resolved], "next", &[("x", "fixed"), ("y", "new")]);
    let entry = |id: &Oid| MappedCommit { source: source.clone(), replayed: id.clone() };
    for (case, resolution, remaining, end, mapped) in [
        ("resolved kept", &resolved, vec![], &resolved, vec![entry(&resolved)]),
        ("resolved emptied", &emptied, vec![], &tip, vec![entry(&tip)]),
        ("remaining replayed onto resolved", &resolved, vec![next.clone()], &new,
            vec![entry(&resolved), MappedCommit { source: next, replayed: new.clone() }]),
    ] {
        let result = replay_mapped_continued_in(
            &git, &onto, &source, resolution, &tip, &remaining, &Receipts(&|_| false),
        ).unwrap();
        assert_eq!(result.answer, MappedReplay { result: ReplayResult::Clean(end.clone()), mapped }, "{case}");
    }
}

#[test]
fn refuses_a_missing_onto_first_and_a_root_commit() {
    let git = GitMemory::new("repo");
    let root = commit(&git, &[], "root", &[]);
    let onto = commit(&git, &[], "onto", &[]);
    let missing = Oid::parse(&"3".repeat(40)).unwrap();
    for (case, target, error) in [
        ("onto missing", &missing, JoinError::OntoMissing(missing.clone())),
        ("root commit", &onto, JoinError::RootCommit(root.clone())),
    ] {
        let result = replay_mapped_continued_in(&git, target, &root, &onto, &onto, &[], &Receipts(&|_| false));
        assert_eq!(result, Err(error), "{case}");
    }
}
