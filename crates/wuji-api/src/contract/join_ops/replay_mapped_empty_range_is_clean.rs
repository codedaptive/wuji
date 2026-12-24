use crate::contract::{commit, create_ref, JoinOwner};
use crate::{GitHistory, GitObjects, GitRefs, JoinOps};
use wuji_types::{MappedReplay, Receipts, ReplayResult, Settled};

pub fn replay_mapped_empty_range_is_clean<O: JoinOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let git = git(&owner);
    let base = commit(git, &[], &[], "base\n");
    let onto = commit(git, &[], &[], "onto\n");
    create_ref(git, "refs/heads/topic", &base);
    let result = owner.join().replay_mapped(&base, "refs/heads/topic", &onto, &Receipts(&|_| false));
    assert_eq!(result, Ok(Settled { answer: MappedReplay { result: ReplayResult::Clean(onto), mapped: vec![] }, settled: vec![] }));
}
