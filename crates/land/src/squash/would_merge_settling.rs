//! would_merge_settling: whether a zone's squash merges into integration, by a trial merge with its receipt paths
//! settled to integration's side.
//! No unit test: it runs git; would_merge_from_tests covers its answer and join's settle_in_tests the settling. In a
//! throwaway repository, tests/squash_zit/receipt_cases.rs covers it (would_merge_settles_receipts_to_integration),
//! and with no receipts would_merge_cases.rs (would_merge_says_yes_when_integration_is_origin,
//! would_merge_says_no_with_the_conflicted_files) and info_attributes_cases.rs
//! (info_attributes_union_makes_squash_and_would_merge_yes, info_attributes_absent_reports_conflicts).

use crate::squash::{
    check_attr_source, git_error_from_join, read_tip, would_merge_from, LandRefs, Squash, SquashError, WouldMerge,
};
use gitio::Git;
use join::{settle_receipts, Receipts, Settled};

/// Merges `squash.commit` into the tip of `refs/heads/<integration_branch>` with that tip as the attribute source
/// (checked to exist first), then settle_receipts takes each conflicted path `receipts` matches from the
/// integration tip's side. The settled merge answers: Yes when clean, No with the files left; `settled` names the
/// paths settled. No ref moves and no commit is written, but git's merge-tree and the settling write tree objects,
/// which nothing keeps (not read only). A settle refusal is Git (git_error_from_join).
pub fn would_merge_settling(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    receipts: &Receipts,
) -> Result<Settled<WouldMerge>, SquashError> {
    let integration = read_tip(git, &format!("refs/heads/{}", refs.integration_branch))?;
    check_attr_source(git, &integration)?;
    let outcome = git.merge_tree(&integration, None, &integration, &squash.commit).map_err(SquashError::Git)?;
    let Settled { answer, settled } =
        settle_receipts(git, &integration, outcome, receipts).map_err(|e| SquashError::Git(git_error_from_join(e)))?;
    Ok(Settled { answer: would_merge_from(answer), settled })
}
