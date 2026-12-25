use crate::contract::LandOwner;
use crate::LandOps;
use wuji_types::{EvidenceError, Oid};

pub fn record_evidence_refuses_a_bad_name<O: LandOwner>(make: impl Fn() -> O) {
    let commit = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    for bad in ["", "Unit", "a/b", "abcdefghijabcdefghijabcdefghijabcdefghijk"] {
        let owner = make();
        let result = owner.land().record_evidence(bad, &commit, "tester", "passed", None);
        match result {
            Err(EvidenceError::BadName { name }) => assert_eq!(name, bad),
            other => panic!("expected BadName for {bad:?}, got {other:?}"),
        }
    }
}
