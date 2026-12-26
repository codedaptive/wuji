use wuji_types::{find_undo_target, OpRecord, OplogError};

use super::undo_error_report;
use verbs::report::{Holder, Report};

pub fn later_op_refusal(records: &[OpRecord], index: usize, scope: &[String], holder: Holder) -> Option<Report> {
    let target = records.get(index)?;
    let later = records.get(find_undo_target(records, scope).filter(|&found| found != index)?)?;
    let moved = later.moves.iter().find(|one| scope.contains(&one.refname))?;
    let left = target.moves.iter().find(|one| one.refname == moved.refname).map(|one| &one.new);
    let since = OplogError::MovedSince {
        op_id: target.op_id.clone(),
        refname: moved.refname.clone(),
        left: left.filter(|oid| !oid.is_zero()).cloned(),
        actual: Some(moved.new.clone()).filter(|oid| !oid.is_zero()),
        moved_by: Some((later.op_id.clone(), later.actor.clone())),
    };
    Some(undo_error_report(&since, holder))
}
