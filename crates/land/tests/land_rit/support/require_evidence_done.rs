//! A metadata/recovery fixture must reach land_batch_checked_settling's operation, not silently accept a refusal.
use join::Settled;
use land::EvidenceChecked;
use std::fmt::Debug;

pub fn require_evidence_done<T: Debug>(answer: Settled<EvidenceChecked<T>>) -> T {
    match answer.answer {
        EvidenceChecked::Done(done) => done,
        refused => panic!("fixture evidence rule must allow the operation: {refused:?}"),
    }
}
