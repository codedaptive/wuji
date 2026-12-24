use crate::contract::{commit, JoinOwner};
use crate::{GitHistory, GitObjects, GitRefs, JoinOps};
use wuji_types::{JoinError, Oid, Receipts};

pub fn replay_mapped_by_id_refuses_a_missing_tip<O: JoinOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let onto = commit(git(&owner), &[], &[], "onto\n");
    let tip = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let result = owner.join().replay_mapped_by_id(&onto, &tip, &onto, &Receipts(&|_| false));
    assert_eq!(result, Err(JoinError::TipMissing(tip.to_string())));
}
