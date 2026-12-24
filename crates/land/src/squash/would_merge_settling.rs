use crate::squash::{
    check_attr_source, git_error_from_join, read_tip, would_merge_from, LandRefs, Squash, SquashError, WouldMerge,
};
use wuji_api::{GitHistory, GitRefs, JoinOps};
use wuji_types::{Receipts, Settled};

pub fn would_merge_settling<G: ?Sized + GitRefs + GitHistory, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
    refs: &LandRefs,
    squash: &Squash,
    receipts: &Receipts,
) -> Result<Settled<WouldMerge>, SquashError> {
    let integration = read_tip(git, &format!("refs/heads/{}", refs.integration_branch))?;
    check_attr_source(git, &integration)?;
    let outcome = git.merge_tree(&integration, None, &integration, &squash.commit).map_err(SquashError::Git)?;
    let Settled { answer, settled } =
        join.settle_receipts(&integration, outcome, receipts).map_err(|e| SquashError::Git(git_error_from_join(e)))?;
    Ok(Settled { answer: would_merge_from(answer), settled })
}
