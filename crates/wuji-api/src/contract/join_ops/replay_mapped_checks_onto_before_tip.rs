use crate::contract::JoinOwner;
use crate::JoinOps;
use wuji_types::{JoinError, Oid, Receipts};

pub fn replay_mapped_checks_onto_before_tip<O: JoinOwner>(make: impl Fn() -> O) {
    let owner = make();
    let onto = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let result = owner.join().replay_mapped(&onto, "refs/heads/missing", &onto, &Receipts(&|_| false));
    assert_eq!(result, Err(JoinError::OntoMissing(onto)));
}
