use wuji_types::Oid;

use super::value_after_move;
use wuji_types::{OpPhase, OpRecord};
use crate::store::{OplogError, RefMove};

pub(crate) fn value_as_of_op(
    records: &[OpRecord],
    op_id: &str,
    refname: &str,
) -> Result<Option<Oid>, OplogError> {
    let pivot = records
        .iter()
        .rposition(|r| r.op_id == op_id)
        .ok_or_else(|| OplogError::UnknownOp { op_id: op_id.to_string() })?;
    let (upto, after) = records.split_at(pivot + 1);
    if let Some(m) = done_moves(upto, refname).last() {
        return Ok(value_after_move(&m.new));
    }
    match done_moves(after, refname).next() {
        Some(m) => Ok(m.old.clone()),
        None => Err(OplogError::ValueUnknown {
            op_id: op_id.to_string(),
            refname: refname.to_string(),
        }),
    }
}

fn done_moves<'a>(records: &'a [OpRecord], refname: &'a str) -> impl Iterator<Item = &'a RefMove> {
    records
        .iter()
        .filter(|r| r.phase == OpPhase::Done)
        .flat_map(|r| r.moves.iter())
        .filter(move |m| m.refname == refname)
}
