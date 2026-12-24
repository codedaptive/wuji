use wuji_types::{PushOutcome, PushRef, PushRefusal};

const ATOMIC_STAND_IN: &str = "atomic push failed";

pub(crate) fn push_refusal(pushes: &[PushRef], outcomes: Vec<PushOutcome>) -> Option<(String, PushRefusal)> {
    let refused: Vec<(String, PushRefusal)> = pushes
        .iter()
        .zip(outcomes)
        .filter_map(|(push, outcome)| match outcome {
            PushOutcome::Refused(refusal) => Some((push.refname.clone(), refusal)),
            PushOutcome::Pushed | PushOutcome::UpToDate => None,
        })
        .collect();
    let own = refused.iter().position(|(_, refusal)| *refusal != PushRefusal::Other(ATOMIC_STAND_IN.to_string()));
    refused.into_iter().nth(own.unwrap_or(0))
}
