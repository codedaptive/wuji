//! The answer inside a checked landing's Done, for ZIT cases run under REQUIRE_NONE; any other answer panics, so a
//! fixture never takes a refusal for a landing. Each target that uses it includes this file as its
//! `require_evidence_done` module.

use land::EvidenceChecked;
use std::fmt::Debug;

pub fn require_evidence_done<T: Debug>(answer: EvidenceChecked<T>) -> T {
    match answer {
        EvidenceChecked::Done(done) => done,
        refused => panic!("the empty evidence rule must let the landing go on: {refused:?}"),
    }
}
