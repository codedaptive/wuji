use std::fmt::Debug;
use wuji_types::{EvidenceChecked, Settled};

pub fn require_evidence_done<T: Debug>(answer: Settled<EvidenceChecked<T>>) -> T {
    match answer.answer {
        EvidenceChecked::Done(done) => done,
        refused => panic!("the empty evidence rule must let the landing go on: {refused:?}"),
    }
}
