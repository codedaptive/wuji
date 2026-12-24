use wuji_types::{CommitInfo, Oid};

use super::{RereviewError, RereviewPlan};

pub(crate) fn plan_rereview(
    reviewed: &Oid,
    old: &CommitInfo,
    new: &Oid,
    now: &CommitInfo,
) -> Result<RereviewPlan, RereviewError> {
    if old.tree == now.tree && old.parents == now.parents {
        return Ok(RereviewPlan::NothingChanged);
    }
    let reviewed_base = old.parents.first().ok_or_else(|| RereviewError::NoParent { commit: reviewed.clone() })?;
    let new_base = now.parents.first().ok_or_else(|| RereviewError::NoParent { commit: new.clone() })?;
    Ok(RereviewPlan::RangeDiff { reviewed_base: reviewed_base.clone(), new_base: new_base.clone() })
}
