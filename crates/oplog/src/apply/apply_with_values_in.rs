use wuji_api::OplogStore;



use super::apply_held::apply_held;
use wuji_types::{Op, ValuedOutcome};
use super::hold_oplog;
use crate::store::OplogError;

pub fn apply_with_values_in<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    store: OplogStore<'_>,
    op: &Op,
    values: &[(String, String)],
) -> Result<ValuedOutcome, OplogError> {
    hold_oplog(store, &op.key, || apply_held(git, store, op, values))
}
