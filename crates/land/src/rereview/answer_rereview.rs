use wuji_api::{GitHistory, GitObjects};
use wuji_types::{Oid, RereviewAnswer, RereviewError};

use crate::squash::read_wuji_trailers;

use super::{plan_rereview, range_diff_answer, same_change, same_patch, RereviewPlan};

pub fn answer_rereview<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    reviewed: &Oid,
    new: &Oid,
) -> Result<RereviewAnswer, RereviewError> {
    let old = git.commit_info(reviewed).map_err(RereviewError::Git)?;
    let now = git.commit_info(new).map_err(RereviewError::Git)?;
    let reviewed_trailers = read_wuji_trailers(git, &old.message).map_err(RereviewError::Trailers)?;
    let new_trailers = read_wuji_trailers(git, &now.message).map_err(RereviewError::Trailers)?;
    same_change(reviewed, &reviewed_trailers, new, &new_trailers)?;
    let plan = plan_rereview(reviewed, &old, new, &now)?;
    match &plan {
        RereviewPlan::NothingChanged => Ok(RereviewAnswer {
            text: format!("nothing changed: {new} has the same tree and parents as {reviewed}\n"),
            same_patch: same_patch(&plan, None, None),
        }),
        RereviewPlan::RangeDiff { reviewed_base, new_base } => {
            let text = git.range_diff_ranges(reviewed_base, reviewed, new_base, new).map_err(RereviewError::Git)?;
            range_diff_answer(&plan, text, git.patch_id(reviewed), git.patch_id(new))
        }
    }
}
