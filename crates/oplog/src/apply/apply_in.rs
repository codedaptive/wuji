use wuji_api::OplogStore;



use wuji_types::{ApplyOutcome, Op};
use super::apply_with_values_in;
use crate::store::OplogError;

pub fn apply_in<G: ?Sized + wuji_api::GitRefs>(git: &G, store: OplogStore<'_>, op: &Op) -> Result<ApplyOutcome, OplogError> {
    apply_with_values_in(git, store, op, &[]).map(|v| v.outcome)
}
