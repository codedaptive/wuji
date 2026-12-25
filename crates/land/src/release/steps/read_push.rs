use wuji_types::{PushLease, PushOutcome, PushRef, PushRefusal};

use super::PushVerdict;

const ATOMIC: &str = "atomic push failed";

pub(crate) fn read_push(refs: &[PushRef], outcomes: &[PushOutcome]) -> PushVerdict {
    if refs.len() != outcomes.len() {
        return PushVerdict::Mismatch;
    }
    let refused: Vec<(&PushRef, &PushRefusal)> = refs
        .iter()
        .zip(outcomes)
        .filter_map(|(sent, outcome)| match outcome {
            PushOutcome::Refused(why) => Some((sent, why)),
            _ => None,
        })
        .collect();
    if let Some((sent, _)) = refused.iter().find(|(_, why)| **why == PushRefusal::StaleLease) {
        return PushVerdict::Stale { refname: sent.refname.clone() };
    }
    let collateral = PushRefusal::Other(ATOMIC.to_string());
    if let Some((sent, why)) = refused.iter().find(|(_, why)| **why != collateral) {
        return PushVerdict::Refused { refname: sent.refname.clone(), reason: reason(why) };
    }
    if !refused.is_empty() {
        return PushVerdict::AtomicOnly { git_line: ATOMIC.to_string() };
    }
    let created = refs
        .iter()
        .zip(outcomes)
        .filter(|(sent, outcome)| sent.lease == PushLease::Absent && **outcome == PushOutcome::Pushed)
        .map(|(sent, _)| sent.refname.clone())
        .collect();
    PushVerdict::Done { created }
}

fn reason(why: &PushRefusal) -> String {
    match why {
        PushRefusal::Hook => "declined by a hook".to_string(),
        PushRefusal::NonFastForward => "non-fast-forward".to_string(),
        PushRefusal::StaleLease => "stale lease".to_string(),
        PushRefusal::Other(text) => text.clone(),
    }
}
