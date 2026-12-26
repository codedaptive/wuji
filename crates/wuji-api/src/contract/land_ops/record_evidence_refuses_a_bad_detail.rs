use crate::contract::LandOwner;
use crate::LandOps;
use wuji_types::{EvidenceError, Oid};

pub fn record_evidence_refuses_a_bad_detail<O: LandOwner>(make: impl Fn() -> O) {
    let commit = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    for bad in ["two\nlines", "carriage\rreturn"] {
        let owner = make();
        let result = owner.land().record_evidence("unit-tests", &commit, "tester", bad, None);
        match result {
            Err(EvidenceError::BadDetail { detail }) => assert_eq!(detail, bad),
            other => panic!("expected BadDetail for {bad:?}, got {other:?}"),
        }
    }
}
