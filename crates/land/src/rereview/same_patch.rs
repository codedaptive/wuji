use wuji_types::PatchId;

use super::RereviewPlan;

pub(crate) fn same_patch(plan: &RereviewPlan, reviewed_patch: Option<&PatchId>, new_patch: Option<&PatchId>) -> bool {
    match (plan, reviewed_patch, new_patch) {
        (RereviewPlan::NothingChanged, _, _) => true,
        (RereviewPlan::RangeDiff { .. }, Some(reviewed), Some(new)) => reviewed == new,
        (RereviewPlan::RangeDiff { .. }, _, _) => false,
    }
}
