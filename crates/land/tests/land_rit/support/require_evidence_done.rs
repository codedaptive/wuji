//! A metadata/recovery fixture must reach the checked entry's operation, not silently accept a refusal.
use land::EvidenceChecked;
use std::fmt::Debug;

pub fn require_evidence_done<T: Debug>(answer: EvidenceChecked<T>) -> T {
    match answer {
        EvidenceChecked::Done(done) => done,
        refused => panic!("fixture evidence rule must allow the operation: {refused:?}"),
    }
}
