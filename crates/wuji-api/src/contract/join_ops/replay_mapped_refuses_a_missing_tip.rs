use crate::contract::{commit, JoinOwner};
use crate::{GitHistory, GitObjects, GitRefs, JoinOps};
use wuji_types::{JoinError, Receipts};

pub fn replay_mapped_refuses_a_missing_tip<O: JoinOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let onto = commit(git(&owner), &[], &[], "onto\n");
    let result = owner.join().replay_mapped(&onto, "refs/heads/missing", &onto, &Receipts(&|_| false));
    assert_eq!(result, Err(JoinError::TipMissing("refs/heads/missing".into())));
}
