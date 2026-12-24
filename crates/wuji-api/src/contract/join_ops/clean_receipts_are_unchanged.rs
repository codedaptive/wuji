use crate::contract::JoinOwner;
use crate::JoinOps;
use wuji_types::{MergeTreeOutcome, Oid, Receipts, Settled};

pub fn clean_receipts_are_unchanged<O: JoinOwner>(make: impl Fn() -> O) {
    let owner = make();
    let id = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let result = owner.join().settle_receipts(&id, MergeTreeOutcome::Clean(id.clone()), &Receipts(&|_| false));
    assert_eq!(result, Ok(Settled { answer: MergeTreeOutcome::Clean(id), settled: vec![] }));
}
