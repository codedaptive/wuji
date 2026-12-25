use wuji_types::{GitError, PatchId, RereviewAnswer, RereviewError};

use super::{same_patch, RereviewPlan};

pub(crate) fn range_diff_answer(
    plan: &RereviewPlan,
    text: String,
    reviewed_patch: Result<Option<PatchId>, GitError>,
    new_patch: Result<Option<PatchId>, GitError>,
) -> Result<RereviewAnswer, RereviewError> {
    let reviewed = reviewed_patch.map_err(RereviewError::Git)?;
    let new = new_patch.map_err(RereviewError::Git)?;
    Ok(RereviewAnswer { text, same_patch: same_patch(plan, reviewed.as_ref(), new.as_ref()) })
}
