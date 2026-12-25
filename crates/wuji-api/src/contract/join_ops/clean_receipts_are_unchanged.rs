use crate::contract::JoinOwner;
use crate::JoinOps;
use wuji_types::{MergeTreeOutcome, Oid, Receipts, Settled};

pub fn clean_receipts_are_unchanged<O: JoinOwner>(make: impl Fn() -> O) {
    let owner = make();
    let onto = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let inside = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let result = owner.join().settle_receipts(&onto, MergeTreeOutcome::Clean(inside.clone()), &Receipts(&|_| false));
    assert_eq!(result, Ok(Settled { answer: MergeTreeOutcome::Clean(inside), settled: vec![] }));
}
