use wuji_types::Oid;

use super::value_as_of_op;
use wuji_types::OpRecord;
use crate::store::{zero_oid_like, OplogError, RefMove};

pub fn plan_restore(
    records: &[OpRecord],
    op_id: &str,
    current: &[(String, Option<Oid>)],
) -> Result<Vec<RefMove>, OplogError> {
    if !records.iter().any(|r| r.op_id == op_id) {
        return Err(OplogError::UnknownOp { op_id: op_id.to_string() });
    }
    let mut moves = Vec::new();
    for (i, (refname, cur)) in current.iter().enumerate() {
        if current[..i].iter().any(|(seen, _)| seen == refname) {
            continue;
        }
        let new = match (value_as_of_op(records, op_id, refname)?, cur) {
            (Some(target), Some(c)) if target == *c => continue,
            (None, None) => continue,
            (Some(target), _) => target,
            (None, Some(c)) => zero_oid_like(c)?,
        };
        moves.push(RefMove { refname: refname.clone(), old: cur.clone(), new });
    }
    Ok(moves)
}
