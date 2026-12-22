use wuji_types::Oid;

use super::RecoveryDecision;
use crate::store::{move_changes, RefMove};

pub fn decide_recovery(refs: &[(RefMove, Option<Oid>)]) -> RecoveryDecision {
    let changing_at_new: Vec<bool> = refs
        .iter()
        .filter(|(m, _)| move_changes(m))
        .map(|(m, actual)| at_new(m, actual.as_ref()))
        .collect();
    if changing_at_new.iter().all(|&b| b) {
        return RecoveryDecision::Done;
    }
    if changing_at_new.contains(&true) {
        return RecoveryDecision::Mixed(refs.to_vec());
    }
    RecoveryDecision::Failed(refs.to_vec())
}

fn at_new(m: &RefMove, actual: Option<&Oid>) -> bool {
    match actual {
        None => m.new.is_zero(),
        Some(oid) => *oid == m.new,
    }
}
