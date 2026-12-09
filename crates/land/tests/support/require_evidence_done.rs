//! The answer inside a settled, checked landing's Done (land_batch_checked_settling's), for ZIT cases run under
//! REQUIRE_NONE with a matcher that matches nothing; any other answer panics, so a fixture never takes a refusal for a
//! landing. Each target that uses it includes this file as its `require_evidence_done` module.

use join::Settled;
use land::EvidenceChecked;
use std::fmt::Debug;

pub fn require_evidence_done<T: Debug>(answer: Settled<EvidenceChecked<T>>) -> T {
    match answer.answer {
        EvidenceChecked::Done(done) => done,
        refused => panic!("the empty evidence rule must let the landing go on: {refused:?}"),
    }
}
