use crate::contract::LandOwner;
use crate::LandOps;
use wuji_types::{EvidenceError, Oid};

pub fn record_evidence_checks_the_name_before_the_detail<O: LandOwner>(make: impl Fn() -> O) {
    let owner = make();
    let commit = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let result = owner.land().record_evidence("unit tests", &commit, "tester", "two\nlines", None);
    match result {
        Err(EvidenceError::BadName { name }) => assert_eq!(name, "unit tests"),
        other => panic!("expected BadName, got {other:?}"),
    }
}
