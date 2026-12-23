use wuji_types::Oid;

use super::{last_mover, value_after_move};
use wuji_types::OpRecord;
use crate::store::{move_changes, zero_oid_like, OplogError, RefMove};

pub(crate) fn plan_undo(
    records: &[OpRecord],
    target: usize,
    current: &[(String, Option<Oid>)],
) -> Result<Vec<RefMove>, OplogError> {
    let op = &records[target];
    let mut moves = Vec::new();
    for m in op.moves.iter().filter(|m| move_changes(m)) {
        let left = value_after_move(&m.new);
        let actual = current
            .iter()
            .find(|(name, _)| *name == m.refname)
            .and_then(|(_, value)| value.clone());
        if actual != left {
            return Err(OplogError::MovedSince {
                op_id: op.op_id.clone(),
                refname: m.refname.clone(),
                left,
                actual,
                moved_by: last_mover(records, target, &m.refname)
                    .map(|r| (r.op_id.clone(), r.actor.clone())),
            });
        }
        moves.push(RefMove {
            refname: m.refname.clone(),
            old: left,
            new: match &m.old {
                Some(old) => old.clone(),
                None => zero_oid_like(&m.new)?,
            },
        });
    }
    Ok(moves)
}
